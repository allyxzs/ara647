//! Núcleo do ARA 647: lê vCard (.vcf) e CSV de várias fontes locais,
//! normaliza telefone/e-mail, funde duplicados (mesmo telefone,
//! e-mail ou nome), aponta conflitos e monta o plano de
//! sincronização (o que criar/atualizar em cada fonte) para a agenda
//! ficar igual em todos os serviços. Nada sai da máquina: aplicar o
//! plano num serviço de verdade é passo seu, com as suas credenciais
//! fora daqui — este agente nunca pede senha nem acessa a rede.

use crate::json;
use std::collections::BTreeMap;

pub const VERSAO: &str = "1.0.0";
pub const PORTA: u16 = 6470;
/// Data de referência fixa da demo (determinística, offline).
pub const DATA_REFERENCIA: &str = "2026-12-15";

#[derive(Debug, Clone, PartialEq)]
pub struct Contato {
    pub nome: String,
    pub telefones: Vec<String>,
    pub emails: Vec<String>,
    pub organizacao: String,
    pub fonte: String,
    pub atualizado: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Fundido {
    pub nome: String,
    pub telefones: Vec<String>,
    pub emails: Vec<String>,
    pub organizacoes: Vec<String>,
    pub fontes: Vec<String>,
    pub atualizado: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Resultado {
    pub entradas: usize,
    pub fontes: Vec<String>,
    pub contatos: Vec<Fundido>,
    pub conflitos: Vec<String>,
    pub plano: Vec<String>,
}

impl Resultado {
    pub fn duplicados_fundidos(&self) -> usize {
        self.entradas.saturating_sub(self.contatos.len())
    }
}

/// Telefone brasileiro/internacional -> formato E.164 simplificado.
/// "(11) 98765-4321" -> "+5511987654321"; "0055..." também entra.
/// Sem DDD (8/9 dígitos) devolve None: não dá para sincronizar com
/// segurança sem saber a área.
pub fn normalizar_telefone(bruto: &str) -> Option<String> {
    let mut digitos: String = bruto.chars().filter(|c| c.is_ascii_digit()).collect();
    if let Some(resto) = digitos.strip_prefix("00") {
        digitos = resto.to_string();
    }
    match digitos.len() {
        10 | 11 => Some(format!("+55{digitos}")),
        12 | 13 if digitos.starts_with("55") => Some(format!("+{digitos}")),
        12..=15 => Some(format!("+{digitos}")),
        _ => None,
    }
}

pub fn normalizar_email(bruto: &str) -> Option<String> {
    let e = bruto.trim().to_lowercase();
    let (antes, depois) = e.split_once('@')?;
    if antes.is_empty() || !depois.contains('.') || depois.starts_with('.')
        || depois.ends_with('.') || e.contains(char::is_whitespace)
    {
        return None;
    }
    Some(e)
}

/// Chave de nome para comparar: minúsculas, sem acento, sem pontuação.
pub fn chave_nome(nome: &str) -> String {
    let mut out = String::new();
    for c in nome.trim().to_lowercase().chars() {
        let c = match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            outro => outro,
        };
        if c.is_alphanumeric() {
            out.push(c);
        } else if !out.ends_with(' ') && !out.is_empty() {
            out.push(' ');
        }
    }
    out.trim().to_string()
}

fn unico(lista: &mut Vec<String>, valor: String) {
    if !valor.is_empty() && !lista.contains(&valor) {
        lista.push(valor);
    }
}

/// Lê um arquivo vCard (2.1/3.0/4.0, campos FN/TEL/EMAIL/ORG/REV).
/// Linhas de continuação (começam com espaço) são desdobradas.
/// NOTE e outros campos são ignorados de propósito (podem conter
/// segredos; não entram em nenhuma saída).
pub fn parse_vcard(texto: &str, fonte: &str) -> Result<Vec<Contato>, String> {
    let mut linhas: Vec<String> = Vec::new();
    for linha in texto.lines() {
        let linha = linha.trim_end_matches('\r');
        if (linha.starts_with(' ') || linha.starts_with('\t')) && !linhas.is_empty() {
            let ultima = linhas.last_mut().unwrap();
            ultima.push_str(linha.trim_start());
        } else {
            linhas.push(linha.to_string());
        }
    }
    let mut contatos = Vec::new();
    let mut atual: Option<Contato> = None;
    for linha in &linhas {
        let (campo_bruto, valor) = match linha.split_once(':') {
            Some((c, v)) => (c, v.trim()),
            None => continue,
        };
        // Campo pode vir "TEL;TYPE=CELL" ou "item1.EMAIL".
        let campo = campo_bruto
            .split(';')
            .next()
            .unwrap_or("")
            .rsplit('.')
            .next()
            .unwrap_or("")
            .to_uppercase();
        match campo.as_str() {
            "BEGIN" if valor.eq_ignore_ascii_case("VCARD") => {
                atual = Some(Contato {
                    nome: String::new(),
                    telefones: Vec::new(),
                    emails: Vec::new(),
                    organizacao: String::new(),
                    fonte: fonte.to_string(),
                    atualizado: String::new(),
                });
            }
            "END" if valor.eq_ignore_ascii_case("VCARD") => {
                if let Some(c) = atual.take() {
                    if c.nome.is_empty() && c.telefones.is_empty() && c.emails.is_empty() {
                        return Err(format!("vCard sem nome/telefone/e-mail na fonte {fonte}"));
                    }
                    contatos.push(c);
                }
            }
            _ => {
                if let Some(c) = atual.as_mut() {
                    match campo.as_str() {
                        "FN" => c.nome = valor.replace("\\,", ",").trim().to_string(),
                        "TEL" => {
                            if let Some(t) = normalizar_telefone(valor) {
                                unico(&mut c.telefones, t);
                            }
                        }
                        "EMAIL" => {
                            if let Some(e) = normalizar_email(valor) {
                                unico(&mut c.emails, e);
                            }
                        }
                        "ORG" => {
                            c.organizacao = valor.split(';').next().unwrap_or("").trim().to_string()
                        }
                        "REV" => c.atualizado = valor.chars().take(10).collect(),
                        _ => {}
                    }
                }
            }
        }
    }
    if contatos.is_empty() {
        return Err(format!("nenhum vCard encontrado na fonte {fonte}"));
    }
    Ok(contatos)
}

fn campos_csv(linha: &str) -> Vec<String> {
    let mut campos = Vec::new();
    let mut atual = String::new();
    let mut aspas = false;
    let mut chars = linha.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if aspas && chars.peek() == Some(&'"') => {
                atual.push('"');
                chars.next();
            }
            '"' => aspas = !aspas,
            ',' if !aspas => {
                campos.push(atual.trim().to_string());
                atual = String::new();
            }
            outro => atual.push(outro),
        }
    }
    campos.push(atual.trim().to_string());
    campos
}

/// Lê CSV com cabeçalho (nome,telefone,email,organizacao,atualizado;
/// aceita sinônimos em inglês). Vários telefones/e-mails separados
/// por ";" ou "|" na mesma célula.
pub fn parse_csv(texto: &str, fonte: &str) -> Result<Vec<Contato>, String> {
    let mut linhas = texto.lines().filter(|l| !l.trim().is_empty());
    let cabecalho = linhas
        .next()
        .ok_or_else(|| format!("CSV vazio na fonte {fonte}"))?;
    let colunas: Vec<String> = campos_csv(cabecalho)
        .iter()
        .map(|c| chave_nome(c).replace(' ', ""))
        .collect();
    let indice = |nomes: &[&str]| colunas.iter().position(|c| nomes.contains(&c.as_str()));
    let i_nome = indice(&["nome", "name", "contato"])
        .ok_or_else(|| format!("CSV da fonte {fonte} sem coluna nome"))?;
    let i_tel = indice(&["telefone", "telefones", "tel", "phone", "celular"]);
    let i_email = indice(&["email", "emails", "mail"]);
    let i_org = indice(&["organizacao", "org", "empresa", "organization", "company"]);
    let i_rev = indice(&["atualizado", "rev", "modificado", "updated"]);
    let pegar = |campos: &[String], i: Option<usize>| -> String {
        i.and_then(|i| campos.get(i)).cloned().unwrap_or_default()
    };
    let mut contatos = Vec::new();
    for linha in linhas {
        let campos = campos_csv(linha);
        let mut c = Contato {
            nome: pegar(&campos, Some(i_nome)),
            telefones: Vec::new(),
            emails: Vec::new(),
            organizacao: pegar(&campos, i_org),
            fonte: fonte.to_string(),
            atualizado: pegar(&campos, i_rev).chars().take(10).collect(),
        };
        for bruto in pegar(&campos, i_tel).split([';', '|']) {
            if let Some(t) = normalizar_telefone(bruto) {
                unico(&mut c.telefones, t);
            }
        }
        for bruto in pegar(&campos, i_email).split([';', '|']) {
            if let Some(e) = normalizar_email(bruto) {
                unico(&mut c.emails, e);
            }
        }
        if c.nome.is_empty() && c.telefones.is_empty() && c.emails.is_empty() {
            continue;
        }
        contatos.push(c);
    }
    if contatos.is_empty() {
        return Err(format!("nenhum contato no CSV da fonte {fonte}"));
    }
    Ok(contatos)
}

/// Formato de seções (UI e arquivos colados):
/// `=== fonte: celular (vcard)` seguido do conteúdo, e assim por
/// diante. Sem seções, detecta vCard x CSV e chama a fonte de "colado".
pub fn parse_secoes(texto: &str) -> Result<Vec<Contato>, String> {
    let mut secoes: Vec<(String, String, String)> = Vec::new();
    for linha in texto.lines() {
        if let Some(resto) = linha.trim().strip_prefix("=== fonte:") {
            let resto = resto.trim();
            let (nome, formato) = match resto.rsplit_once('(') {
                Some((n, f)) => (n.trim().to_string(), f.trim_end_matches(')').trim().to_lowercase()),
                None => (resto.to_string(), String::new()),
            };
            secoes.push((nome, formato, String::new()));
        } else if let Some((_, _, corpo)) = secoes.last_mut() {
            corpo.push_str(linha);
            corpo.push('\n');
        }
    }
    if secoes.is_empty() {
        if texto.contains("BEGIN:VCARD") {
            return parse_vcard(texto, "colado");
        }
        return parse_csv(texto, "colado");
    }
    let mut todos = Vec::new();
    for (nome, formato, corpo) in &secoes {
        let lidos = if formato == "csv" || (formato.is_empty() && !corpo.contains("BEGIN:VCARD")) {
            parse_csv(corpo, nome)?
        } else {
            parse_vcard(corpo, nome)?
        };
        todos.extend(lidos);
    }
    Ok(todos)
}

struct Uniao(Vec<usize>);
impl Uniao {
    fn raiz(&mut self, mut i: usize) -> usize {
        while self.0[i] != i {
            self.0[i] = self.0[self.0[i]];
            i = self.0[i];
        }
        i
    }
    fn juntar(&mut self, a: usize, b: usize) {
        let (ra, rb) = (self.raiz(a), self.raiz(b));
        if ra != rb {
            self.0[rb] = ra;
        }
    }
}

/// Funde duplicados e monta conflitos + plano de sincronização.
pub fn fundir(contatos: Vec<Contato>) -> Resultado {
    let entradas = contatos.len();
    let mut fontes: Vec<String> = Vec::new();
    for c in &contatos {
        unico(&mut fontes, c.fonte.clone());
    }
    fontes.sort();

    let mut uniao = Uniao((0..entradas).collect());
    let mut por_chave: BTreeMap<String, usize> = BTreeMap::new();
    for (i, c) in contatos.iter().enumerate() {
        let mut chaves: Vec<String> = c.telefones.iter().map(|t| format!("tel:{t}")).collect();
        chaves.extend(c.emails.iter().map(|e| format!("email:{e}")));
        let nome = chave_nome(&c.nome);
        if !nome.is_empty() {
            chaves.push(format!("nome:{nome}"));
        }
        for chave in chaves {
            match por_chave.get(&chave) {
                Some(&j) => uniao.juntar(i, j),
                None => {
                    por_chave.insert(chave, i);
                }
            }
        }
    }
    let mut grupos: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for i in 0..entradas {
        let r = uniao.raiz(i);
        grupos.entry(r).or_default().push(i);
    }

    let mut fundidos: Vec<(Fundido, Vec<usize>)> = Vec::new();
    let mut conflitos: Vec<String> = Vec::new();
    for membros in grupos.values() {
        let mut f = Fundido {
            nome: String::new(),
            telefones: Vec::new(),
            emails: Vec::new(),
            organizacoes: Vec::new(),
            fontes: Vec::new(),
            atualizado: String::new(),
        };
        // Nome exibido: o da entrada mais recente (empate: a mais longa).
        let mut melhor: Option<&Contato> = None;
        for &i in membros {
            let c = &contatos[i];
            for t in &c.telefones {
                unico(&mut f.telefones, t.clone());
            }
            for e in &c.emails {
                unico(&mut f.emails, e.clone());
            }
            unico(&mut f.organizacoes, c.organizacao.clone());
            unico(&mut f.fontes, c.fonte.clone());
            if c.atualizado > f.atualizado {
                f.atualizado = c.atualizado.clone();
            }
            let vence = match melhor {
                None => true,
                Some(m) => {
                    c.atualizado > m.atualizado
                        || (c.atualizado == m.atualizado && c.nome.len() > m.nome.len())
                }
            };
            if vence && !c.nome.is_empty() {
                melhor = Some(c);
            }
        }
        f.nome = melhor.map(|c| c.nome.clone()).unwrap_or_default();
        f.telefones.sort();
        f.emails.sort();
        f.organizacoes.sort();
        f.fontes.sort();

        let nomes: Vec<String> = {
            let mut v: Vec<String> = Vec::new();
            for &i in membros {
                let chave = chave_nome(&contatos[i].nome);
                if !chave.is_empty() && !v.iter().any(|n| chave_nome(n) == chave) {
                    v.push(contatos[i].nome.clone());
                }
            }
            v
        };
        if nomes.len() > 1 {
            conflitos.push(format!(
                "mesmo telefone/e-mail com nomes diferentes: {}",
                nomes.join(" × ")
            ));
        }
        if f.organizacoes.len() > 1 {
            conflitos.push(format!(
                "organizações divergentes para {}: {}",
                f.nome,
                f.organizacoes.join(" × ")
            ));
        }
        // Homônimo provável: duas entradas completas sem canal comum.
        let completos: Vec<&Contato> = membros
            .iter()
            .map(|&i| &contatos[i])
            .filter(|c| !c.telefones.is_empty() && !c.emails.is_empty())
            .collect();
        let mut homonimo = false;
        for a in 0..completos.len() {
            for b in (a + 1)..completos.len() {
                let (x, y) = (completos[a], completos[b]);
                let tel_comum = x.telefones.iter().any(|t| y.telefones.contains(t));
                let email_comum = x.emails.iter().any(|e| y.emails.contains(e));
                if !tel_comum && !email_comum {
                    homonimo = true;
                }
            }
        }
        if homonimo {
            conflitos.push(format!(
                "possível homônimo: {} aparece com telefone e e-mail sem interseção entre fontes — confira antes de sincronizar",
                f.nome
            ));
        }
        fundidos.push((f, membros.clone()));
    }
    fundidos.sort_by(|a, b| chave_nome(&a.0.nome).cmp(&chave_nome(&b.0.nome)));
    conflitos.sort();

    // Plano: para cada contato e cada fonte, criar se falta,
    // atualizar se a cópia da fonte está incompleta.
    let mut plano: Vec<String> = Vec::new();
    for (f, membros) in &fundidos {
        for fonte in &fontes {
            if !f.fontes.contains(fonte) {
                plano.push(format!("criar '{}' em {fonte}", f.nome));
                continue;
            }
            let mut faltam: Vec<String> = Vec::new();
            let da_fonte: Vec<&Contato> = membros
                .iter()
                .map(|&i| &contatos[i])
                .filter(|c| &c.fonte == fonte)
                .collect();
            for t in &f.telefones {
                if !da_fonte.iter().any(|c| c.telefones.contains(t)) {
                    faltam.push(format!("telefone {t}"));
                }
            }
            for e in &f.emails {
                if !da_fonte.iter().any(|c| c.emails.contains(e)) {
                    faltam.push(format!("e-mail {e}"));
                }
            }
            if faltam.is_empty() {
                plano.push(format!("'{}' já está igual em {fonte}", f.nome));
            } else {
                plano.push(format!(
                    "atualizar '{}' em {fonte} (faltam: {})",
                    f.nome,
                    faltam.join(", ")
                ));
            }
        }
    }

    Resultado {
        entradas,
        fontes,
        contatos: fundidos.into_iter().map(|(f, _)| f).collect(),
        conflitos,
        plano,
    }
}

pub fn resultado_json(r: &Resultado) -> String {
    let contatos: Vec<String> = r
        .contatos
        .iter()
        .map(|c| {
            format!(
                "{{\"nome\":{},\"telefones\":{},\"emails\":{},\"organizacoes\":{},\"fontes\":{},\"atualizado\":{}}}",
                json::texto(&c.nome),
                json::lista(&c.telefones),
                json::lista(&c.emails),
                json::lista(&c.organizacoes),
                json::lista(&c.fontes),
                json::texto(&c.atualizado),
            )
        })
        .collect();
    format!(
        "{{\"ok\":true,\"agente\":\"ara647\",\"data_referencia\":{},\"entradas\":{},\
         \"fontes\":{},\"total\":{},\"duplicados_fundidos\":{},\"contatos\":[{}],\
         \"conflitos\":{},\"plano\":{}}}",
        json::texto(DATA_REFERENCIA),
        r.entradas,
        json::lista(&r.fontes),
        r.contatos.len(),
        r.duplicados_fundidos(),
        contatos.join(","),
        json::lista(&r.conflitos),
        json::lista(&r.plano),
    )
}

pub fn relatorio(r: &Resultado) -> String {
    let mut out = format!(
        "ARA 647 · Sincronizador de Contatos (referência {DATA_REFERENCIA})\n\
         Fontes: {} · entradas: {} · contatos após fusão: {} · duplicados fundidos: {}\n\nAgenda fundida:\n",
        r.fontes.join(", "),
        r.entradas,
        r.contatos.len(),
        r.duplicados_fundidos()
    );
    for c in &r.contatos {
        out.push_str(&format!(
            "  {} — {} · {} · fontes: {}\n",
            c.nome,
            if c.telefones.is_empty() { "sem telefone".into() } else { c.telefones.join(", ") },
            if c.emails.is_empty() { "sem e-mail".into() } else { c.emails.join(", ") },
            c.fontes.join(", ")
        ));
    }
    out.push_str(&format!("\nConflitos ({}):\n", r.conflitos.len()));
    for conflito in &r.conflitos {
        out.push_str(&format!("  ⚠ {conflito}\n"));
    }
    out.push_str(&format!("\nPlano de sincronização ({} passos):\n", r.plano.len()));
    for passo in &r.plano {
        out.push_str(&format!("  · {passo}\n"));
    }
    out
}

/// Exporta a agenda fundida como vCard 3.0 (para importar onde quiser).
pub fn exportar_vcard(r: &Resultado) -> String {
    let mut out = String::new();
    for c in &r.contatos {
        out.push_str("BEGIN:VCARD\nVERSION:3.0\n");
        out.push_str(&format!("FN:{}\n", c.nome.replace(',', "\\,")));
        for t in &c.telefones {
            out.push_str(&format!("TEL;TYPE=CELL:{t}\n"));
        }
        for e in &c.emails {
            out.push_str(&format!("EMAIL:{e}\n"));
        }
        if let Some(org) = c.organizacoes.first() {
            out.push_str(&format!("ORG:{org}\n"));
        }
        out.push_str("END:VCARD\n");
    }
    out
}

/// Demo determinística offline: 3 fontes fictícias (celular vCard,
/// gmail CSV, trabalho vCard), 8 entradas.
pub const DEMO_SECOES: &str = "\
=== fonte: celular (vcard)
BEGIN:VCARD
VERSION:3.0
FN:Ana Souza
TEL;TYPE=CELL:(11) 98765-4321
EMAIL:ana@exemplo.com
ORG:Estúdio Luz
REV:2026-12-10
END:VCARD
BEGIN:VCARD
VERSION:3.0
FN:Bruno Lima
TEL;TYPE=CELL:+55 21 97654-3210
REV:2026-12-09
END:VCARD
BEGIN:VCARD
VERSION:3.0
FN:Carla Mendes
TEL:(31) 3456-7890
EMAIL:carla@exemplo.com
END:VCARD
=== fonte: gmail (csv)
nome,telefone,email,organizacao,atualizado
Ana Souza,,ana.souza@exemplo.com,Estúdio Luz,2026-12-12
Bruno Lima,21976543210,bruno@exemplo.com,,2026-12-11
Diego Prado,,diego@exemplo.com,,2026-12-08
=== fonte: trabalho (vcard)
BEGIN:VCARD
VERSION:3.0
FN:Ana Souza
TEL:+5511987654321
ORG:Luz & Prado
REV:2026-12-14
END:VCARD
BEGIN:VCARD
VERSION:3.0
FN:Elisa Rocha
TEL:(41) 99876-1234
EMAIL:elisa@exemplo.com
END:VCARD
";

pub fn demo() -> Resultado {
    fundir(parse_secoes(DEMO_SECOES).expect("demo válida"))
}
