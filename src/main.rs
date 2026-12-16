//! CLI do ARA 755 · Gravador de APIs:
//! demo, reproduzir, mascarar, grafico, serve, --version, --help.

use std::process::ExitCode;

use ara755::exemplo::replay_demo;
use ara755::grafico::grafico_svg;
use ara755::json::{fita_json, relatorio_json};
use ara755::nucleo::{analisar_fita, mascarar_fita, relatorio_texto, reproduzir};
use ara755::web::{servir, PORTA_PADRAO};

const VERSAO: &str = env!("CARGO_PKG_VERSION");

const AJUDA: &str = "\
ARA 755 · Gravador de APIs — tráfego gravado e reproduzido
Grava fitas de requisições/respostas, mascara segredos e reproduz a fita
contra uma gravação atual apontando divergências. 100% local.

Uso:
  ara755 demo                              replay da fita de demonstração
  ara755 reproduzir <gravada> <atual>      diff do replay (sai 2 se divergir)
  ara755 reproduzir <gravada> <atual> --json
  ara755 mascarar <fita.json>              imprime a fita sem segredos
  ara755 grafico [caminho]                 gera o SVG do gravador de rolo
  ara755 serve [porta]                     estúdio em http://127.0.0.1:7550/
  ara755 --version                         versão
  ara755 --help                            esta ajuda

Exemplos:
  ara755 reproduzir exemplo/fita.json exemplo/fita-atual.json
  ara755 mascarar exemplo/fita.json

Nada sai da sua máquina: o servidor escuta só em 127.0.0.1 e não há rede,
contas nem telemetria. Sem crates externas — só a stdlib do Rust.";

fn ler_fita(caminho: &str) -> Result<ara755::nucleo::Fita, String> {
    let texto = std::fs::read_to_string(caminho)
        .map_err(|e| format!("não consegui ler {caminho}: {e}"))?;
    analisar_fita(&texto).map_err(|e| format!("fita inválida em {caminho}: {e}"))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    match comando {
        "demo" => {
            println!("ARA 755 · Gravador de APIs — sessão de demonstração (▶ PLAY)");
            print!("{}", relatorio_texto(&replay_demo()));
            ExitCode::SUCCESS
        }
        "reproduzir" => {
            let json = args.iter().any(|a| a == "--json");
            let arquivos: Vec<&String> = args[1..].iter().filter(|a| *a != "--json").collect();
            if arquivos.len() != 2 {
                eprintln!("uso: ara755 reproduzir <fita-gravada.json> <fita-atual.json> [--json]");
                return ExitCode::from(1);
            }
            match (ler_fita(arquivos[0]), ler_fita(arquivos[1])) {
                (Ok(g), Ok(a)) => {
                    let r = reproduzir(&g, &a);
                    if json {
                        println!("{}", relatorio_json(&r));
                    } else {
                        print!("{}", relatorio_texto(&r));
                    }
                    if r.divergencias.is_empty() {
                        ExitCode::SUCCESS
                    } else {
                        ExitCode::from(2)
                    }
                }
                (Err(e), _) | (_, Err(e)) => {
                    eprintln!("{e}");
                    ExitCode::from(1)
                }
            }
        }
        "mascarar" => match args.get(1) {
            Some(caminho) => match ler_fita(caminho) {
                Ok(f) => {
                    let (mascarada, quantos) = mascarar_fita(&f);
                    eprintln!("{quantos} segredos mascarados");
                    println!("{}", fita_json(&mascarada));
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("{e}");
                    ExitCode::from(1)
                }
            },
            None => {
                eprintln!("uso: ara755 mascarar <fita.json>");
                ExitCode::from(1)
            }
        },
        "grafico" => {
            let caminho = args
                .get(1)
                .cloned()
                .unwrap_or_else(|| "assets/grafico.svg".to_string());
            match std::fs::write(&caminho, grafico_svg()) {
                Ok(()) => {
                    println!("gráfico do gravador de rolo escrito em {caminho}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("não consegui escrever {caminho}: {e}");
                    ExitCode::from(1)
                }
            }
        }
        "serve" => {
            let porta = args
                .get(1)
                .and_then(|p| p.parse::<u16>().ok())
                .unwrap_or(PORTA_PADRAO);
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("não consegui abrir o estúdio na porta {porta}: {e}");
                    ExitCode::from(1)
                }
            }
        }
        "--version" | "-v" => {
            println!("ara755 {VERSAO}");
            ExitCode::SUCCESS
        }
        "--help" | "-h" | "ajuda" => {
            println!("{AJUDA}");
            ExitCode::SUCCESS
        }
        outro => {
            eprintln!("comando desconhecido: {outro}\n");
            println!("{AJUDA}");
            ExitCode::from(1)
        }
    }
}
