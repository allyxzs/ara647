//! ARA 647 — Sincronizador de Contatos (CLI + servidor 127.0.0.1:6470).

use ara647::{grafico, json, nucleo, web};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::ExitCode;

const AJUDA: &str = "\
ARA 647 Sincronizador de Contatos — agenda igual em todos os serviços.

Uso: ara647 <comando> [opções]

Comandos:
  demo                          demonstração offline (3 fontes fictícias)
  fundir ARQ1 ARQ2 [...]        funde .vcf/.csv locais: agenda, conflitos
                                e plano de sincronização (fonte = nome do arquivo)
  fundir --json ARQ1 [...]      o mesmo, em JSON
  exportar ARQ1 [...]           agenda fundida em vCard 3.0 (stdout)
  grafico [ARQUIVO]             gera assets/grafico.svg (ou o caminho dado)
  serve [--porta N]             agenda de couro web em 127.0.0.1:6470
  --version / --help

Tudo local e offline: nenhum serviço é acessado, nenhuma senha é
pedida. O plano diz o que criar/atualizar em cada fonte; aplicar é
passo seu, com as suas credenciais fora daqui.
";

fn ler_fontes(caminhos: &[String]) -> Result<Vec<nucleo::Contato>, String> {
    if caminhos.is_empty() {
        return Err("informe ao menos um arquivo .vcf ou .csv (ex.: exemplo/celular.vcf exemplo/gmail.csv)".into());
    }
    let mut todos = Vec::new();
    for caminho in caminhos {
        let texto = std::fs::read_to_string(caminho)
            .map_err(|e| format!("não li {caminho}: {e}"))?;
        let fonte = std::path::Path::new(caminho)
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| caminho.clone());
        let lidos = if caminho.to_lowercase().ends_with(".csv") {
            nucleo::parse_csv(&texto, &fonte)?
        } else {
            nucleo::parse_vcard(&texto, &fonte)?
        };
        todos.extend(lidos);
    }
    Ok(todos)
}

fn responder(fluxo: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\n\
         Cache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = fluxo.write_all(resposta.as_bytes());
}

fn atender(mut fluxo: TcpStream) {
    let mut buf = vec![0u8; 1 << 20];
    let lidos = fluxo.read(&mut buf).unwrap_or(0);
    let pedido = String::from_utf8_lossy(&buf[..lidos]).to_string();
    let mut partes = pedido.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("").to_string();
    let mut linha = cabecalho.split_whitespace();
    let (metodo, caminho) = (linha.next().unwrap_or(""), linha.next().unwrap_or(""));
    match (metodo, caminho) {
        ("GET", "/") => responder(&mut fluxo, "200 OK", "text/html; charset=utf-8", web::PAGINA),
        ("GET", "/api/health") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            "{\"ok\":true,\"agente\":\"ara647\",\"porta\":6470}",
        ),
        ("GET", "/api/demo") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            &nucleo::resultado_json(&nucleo::demo()),
        ),
        ("POST", "/api/fundir") => match nucleo::parse_secoes(&corpo) {
            Ok(contatos) => responder(
                &mut fluxo,
                "200 OK",
                "application/json; charset=utf-8",
                &nucleo::resultado_json(&nucleo::fundir(contatos)),
            ),
            Err(e) => responder(
                &mut fluxo,
                "400 Bad Request",
                "application/json; charset=utf-8",
                &format!("{{\"erro\":{}}}", json::texto(&e)),
            ),
        },
        _ => responder(
            &mut fluxo,
            "404 Not Found",
            "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada\"}",
        ),
    }
}

fn servir(porta: u16) -> Result<(), String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("não abri 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 647 Sincronizador de Contatos em http://127.0.0.1:{porta} (Ctrl+C para fechar a agenda)");
    for fluxo in ouvinte.incoming() {
        if let Ok(fluxo) = fluxo {
            std::thread::spawn(move || atender(fluxo));
        }
    }
    Ok(())
}

fn executar(args: &[String]) -> Result<(), String> {
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    let resto = &args[1.min(args.len())..];
    match comando {
        "--help" | "-h" | "help" => {
            print!("{AJUDA}");
            Ok(())
        }
        "--version" | "version" => {
            println!("ara647 {}", nucleo::VERSAO);
            Ok(())
        }
        "demo" => {
            print!("{}", nucleo::relatorio(&nucleo::demo()));
            Ok(())
        }
        "fundir" => {
            let json_saida = resto.iter().any(|a| a == "--json");
            let arquivos: Vec<String> = resto.iter().filter(|a| *a != "--json").cloned().collect();
            let resultado = nucleo::fundir(ler_fontes(&arquivos)?);
            if json_saida {
                println!("{}", nucleo::resultado_json(&resultado));
            } else {
                print!("{}", nucleo::relatorio(&resultado));
            }
            Ok(())
        }
        "exportar" => {
            let resultado = nucleo::fundir(ler_fontes(resto)?);
            print!("{}", nucleo::exportar_vcard(&resultado));
            Ok(())
        }
        "grafico" => {
            let destino = resto.first().map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            if let Some(pai) = std::path::Path::new(destino).parent() {
                if !pai.as_os_str().is_empty() {
                    std::fs::create_dir_all(pai).map_err(|e| e.to_string())?;
                }
            }
            std::fs::write(destino, grafico::grafico_svg()).map_err(|e| e.to_string())?;
            println!("gráfico em {destino}");
            Ok(())
        }
        "serve" => {
            let porta: u16 = resto
                .windows(2)
                .find(|j| j[0] == "--porta")
                .and_then(|j| j[1].parse().ok())
                .unwrap_or(nucleo::PORTA);
            servir(porta)
        }
        outro => Err(format!("comando desconhecido: {outro}\n\n{AJUDA}")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::from(1)
        }
    }
}
