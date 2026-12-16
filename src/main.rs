use ara739::grafico::grafico_svg;
use ara739::nucleo::{catalogo, cenario_de_json, demo, simular};
use ara739::{web, NOME, PORTA, VERSAO};
use std::process::ExitCode;

const AJUDA: &str = "\
ARA 739 · Emulador de Dispositivos — celulares e tablets virtuais para testar sem hardware

Uso:
  ara739 demo                     roda o cenário de demonstração (determinístico)
  ara739 simular <cenario.json>   simula um cenário descrito em JSON
  ara739 dispositivos             lista o catálogo de aparelhos virtuais
  ara739 grafico [saida.svg]      gera o gráfico SVG (padrão: assets/grafico.svg)
  ara739 serve                    sobe o gabinete arcade em http://127.0.0.1:7390
  ara739 --version                mostra a versão
  ara739 --help                   mostra esta ajuda

Cenário (JSON): {\"dispositivo\":\"aurora-x1\",\"semente\":739,\"bateria_inicial_pct\":92,
  \"passos\":[{\"rotulo\":\"vídeo\",\"segundos\":300,\"rede\":\"wifi\",
             \"orientacao\":\"paisagem\",\"brilho_pct\":80,\"carga_cpu_pct\":55}]}
Redes: wifi, 4g, offline. Orientações: retrato, paisagem.
Mesma semente + mesmo cenário = mesma linha do tempo, sempre.
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(mensagem) => {
            eprintln!("erro: {mensagem}");
            ExitCode::FAILURE
        }
    }
}

fn executar(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        None | Some("--help") | Some("-h") | Some("ajuda") => {
            print!("{AJUDA}");
            Ok(())
        }
        Some("--version") | Some("-V") | Some("versao") => {
            println!("ara739 {VERSAO}");
            Ok(())
        }
        Some("demo") => {
            print!("{}", demo().para_texto());
            Ok(())
        }
        Some("dispositivos") => {
            println!("{NOME} — catálogo (referência 2026-12-16)");
            for d in catalogo() {
                println!(
                    "  {:<12} {:<12} {:<7} {}×{} @ {} dpi · {} · {} MB RAM · {} mAh · {} núcleos",
                    d.id,
                    d.nome,
                    d.tipo.rotulo(),
                    d.largura_px,
                    d.altura_px,
                    d.densidade_dpi,
                    d.sistema,
                    d.ram_mb,
                    d.bateria_mah,
                    d.nucleos
                );
            }
            Ok(())
        }
        Some("simular") => {
            let caminho = args
                .get(1)
                .ok_or("uso: ara739 simular <cenario.json> (ex.: exemplo/cenario.json)")?;
            let texto = std::fs::read_to_string(caminho)
                .map_err(|e| format!("não consegui ler {caminho}: {e}"))?;
            let cenario = cenario_de_json(&texto)?;
            let resultado = simular(&cenario)?;
            print!("{}", resultado.para_texto());
            Ok(())
        }
        Some("grafico") => {
            let saida = args.get(1).map(String::as_str).unwrap_or("assets/grafico.svg");
            std::fs::write(saida, grafico_svg())
                .map_err(|e| format!("não consegui escrever {saida}: {e}"))?;
            println!("gráfico escrito em {saida}");
            Ok(())
        }
        Some("serve") | Some("servir") => {
            web::servir().map_err(|e| format!("servidor na porta {PORTA}: {e}"))
        }
        Some(outro) => Err(format!("comando desconhecido: '{outro}'\n\n{AJUDA}")),
    }
}
