use ara647::{grafico, nucleo, web};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

#[test]
fn demo_valores_conferidos() {
    let r = nucleo::demo();
    assert_eq!(r.entradas, 8);
    assert_eq!(r.fontes, vec!["celular", "gmail", "trabalho"]);
    assert_eq!(r.contatos.len(), 5);
    assert_eq!(r.duplicados_fundidos(), 3);
    assert_eq!(r.conflitos.len(), 1);
    assert!(r.conflitos[0].contains("organizações divergentes para Ana Souza"));
    assert_eq!(r.plano.len(), 15); // 5 contatos × 3 fontes
    let criar = r.plano.iter().filter(|p| p.starts_with("criar")).count();
    let atualizar = r.plano.iter().filter(|p| p.starts_with("atualizar")).count();
    assert_eq!(criar, 7);
    assert_eq!(atualizar, 4);
    let json = nucleo::resultado_json(&r);
    assert!(json.contains("\"total\":5"), "{json}");
    assert!(json.contains("\"duplicados_fundidos\":3"), "{json}");
}

#[test]
fn normalizacao_telefone_e_email() {
    assert_eq!(nucleo::normalizar_telefone("(11) 98765-4321").unwrap(), "+5511987654321");
    assert_eq!(nucleo::normalizar_telefone("+55 21 97654-3210").unwrap(), "+5521976543210");
    assert_eq!(nucleo::normalizar_telefone("00553134567890").unwrap(), "+553134567890");
    assert_eq!(nucleo::normalizar_telefone("98765-4321"), None); // sem DDD
    assert_eq!(nucleo::normalizar_email("  Ana@Exemplo.COM ").unwrap(), "ana@exemplo.com");
    assert_eq!(nucleo::normalizar_email("sem-arroba"), None);
    assert_eq!(nucleo::chave_nome("José Ávila-Souza"), "jose avila souza");
}

#[test]
fn fusao_por_nome_telefone_e_email() {
    let r = nucleo::demo();
    let ana = &r.contatos[0];
    assert_eq!(ana.nome, "Ana Souza");
    assert_eq!(ana.telefones, vec!["+5511987654321"]);
    assert_eq!(ana.emails, vec!["ana.souza@exemplo.com", "ana@exemplo.com"]);
    assert_eq!(ana.fontes, vec!["celular", "gmail", "trabalho"]);
    let bruno = r.contatos.iter().find(|c| c.nome == "Bruno Lima").unwrap();
    assert_eq!(bruno.telefones, vec!["+5521976543210"]);
    assert_eq!(bruno.emails, vec!["bruno@exemplo.com"]);
}

#[test]
fn homonimo_e_nomes_diferentes_viram_conflito() {
    let texto = "\
=== fonte: a (csv)
nome,telefone,email
João Silva,11911111111,joao1@exemplo.com
=== fonte: b (csv)
nome,telefone,email
João Silva,21922222222,joao2@exemplo.com
Maria Souza,11911111111,maria@exemplo.com
";
    let r = nucleo::fundir(nucleo::parse_secoes(texto).unwrap());
    assert!(r.conflitos.iter().any(|c| c.contains("possível homônimo")), "{:?}", r.conflitos);
    assert!(
        r.conflitos.iter().any(|c| c.contains("nomes diferentes")),
        "{:?}",
        r.conflitos
    );
}

#[test]
fn vcard_note_ignorada_e_csv_aspas() {
    let vcf = "BEGIN:VCARD\nVERSION:3.0\nFN:Fulano\nTEL:11987654321\n\
               NOTE:senha=segredo123\nEND:VCARD\n";
    let contatos = nucleo::parse_vcard(vcf, "x").unwrap();
    let json = nucleo::resultado_json(&nucleo::fundir(contatos));
    assert!(!json.contains("segredo123"), "{json}");
    let csv = "nome,telefone,email,organizacao\n\"Souza, Ana\",11987654321,ana@exemplo.com,\"Luz, Prado\"\n";
    let contatos = nucleo::parse_csv(csv, "y").unwrap();
    assert_eq!(contatos[0].nome, "Souza, Ana");
    assert_eq!(contatos[0].organizacao, "Luz, Prado");
}

#[test]
fn erros_descritivos() {
    assert!(nucleo::parse_vcard("nada aqui", "x").unwrap_err().contains("nenhum vCard"));
    assert!(nucleo::parse_csv("telefone\n1199\n", "x").unwrap_err().contains("sem coluna nome"));
}

#[test]
fn exportar_vcard_roundtrip() {
    let vcf = nucleo::exportar_vcard(&nucleo::demo());
    let relidos = nucleo::parse_vcard(&vcf, "exportado").unwrap();
    assert_eq!(relidos.len(), 5);
    assert!(vcf.contains("FN:Ana Souza"));
    assert!(vcf.contains("TEL;TYPE=CELL:+5511987654321"));
}

#[test]
fn grafico_deterministico_com_valores() {
    let g = grafico::grafico_svg();
    assert_eq!(g, grafico::grafico_svg());
    assert!(g.contains("8 entradas de 3 fontes"), "{g}");
    assert!(g.contains("5 contatos após a fusão"), "{g}");
}

#[test]
fn pagina_e_agenda_de_couro_com_abas() {
    assert!(web::PAGINA.contains("abas alfabéticas"));
    assert!(web::PAGINA.contains("127.0.0.1:6470"));
    assert!(web::PAGINA.contains("/api/fundir"));
}

fn pedir(porta: u16, pedido: &str) -> String {
    let mut fluxo = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    fluxo.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    fluxo.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_health_demo_post_e_pagina() {
    let porta = 16470u16;
    let mut filho: Child = Command::new(env!("CARGO_BIN_EXE_ara647"))
        .args(["serve", "--porta", &porta.to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut pronto = false;
    for _ in 0..50 {
        if TcpStream::connect(("127.0.0.1", porta)).is_ok() {
            pronto = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(pronto, "servidor não subiu");
    let health = pedir(porta, "GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(health.contains("\"ok\":true"), "{health}");
    assert!(health.contains("\"agente\":\"ara647\""), "{health}");
    assert!(health.contains("\"porta\":6470"), "{health}");
    let demo = pedir(porta, "GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(demo.contains("\"total\":5"), "{demo}");
    let pagina = pedir(porta, "GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(pagina.contains("Sincronizador de Contatos"), "{pagina}");
    let corpo = "nome,telefone,email\nZé Teste,11912345678,ze@exemplo.com\n";
    let post = pedir(
        porta,
        &format!(
            "POST /api/fundir HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\n\r\n{corpo}",
            corpo.len()
        ),
    );
    assert!(post.contains("Zé Teste"), "{post}");
    let erro = pedir(
        porta,
        "POST /api/fundir HTTP/1.1\r\nHost: x\r\nContent-Length: 4\r\n\r\nnada",
    );
    assert!(erro.contains("400"), "{erro}");
    filho.kill().unwrap();
    let _ = filho.wait();
}
