//! Servidor web local (só 127.0.0.1) com TcpListener da biblioteca padrão.
//! A página é um gabinete de fliperama: marquee luminoso, tela CRT com o
//! dispositivo virtual, joystick e botões físicos clicáveis e coin slot.

use crate::nucleo::{catalogo, cenario_de_json, demo, simular, CENARIO_EXEMPLO_JSON};
use crate::{PORTA, VERSAO};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

pub struct Resposta {
    pub status: u16,
    pub tipo: &'static str,
    pub corpo: String,
}

fn json_ok(corpo: String) -> Resposta {
    Resposta {
        status: 200,
        tipo: "application/json; charset=utf-8",
        corpo,
    }
}

fn erro(status: u16, mensagem: &str) -> Resposta {
    Resposta {
        status,
        tipo: "application/json; charset=utf-8",
        corpo: format!(
            "{{\"ok\":false,\"erro\":\"{}\"}}",
            crate::json::escapar(mensagem)
        ),
    }
}

/// Roteador puro e testável: método + caminho + corpo → resposta.
pub fn responder(metodo: &str, caminho: &str, corpo: &str) -> Resposta {
    let caminho = caminho.split('?').next().unwrap_or(caminho);
    match (metodo, caminho) {
        ("GET", "/") | ("GET", "/index.html") => Resposta {
            status: 200,
            tipo: "text/html; charset=utf-8",
            corpo: PAGINA.to_string(),
        },
        ("GET", "/api/health") => json_ok(format!(
            "{{\"ok\":true,\"agente\":\"ara739\",\"porta\":{PORTA},\"versao\":\"{VERSAO}\"}}"
        )),
        ("GET", "/api/demo") => json_ok(demo().para_json()),
        ("GET", "/api/dispositivos") => {
            let itens: Vec<String> = catalogo().iter().map(|d| d.para_json()).collect();
            json_ok(format!("{{\"dispositivos\":[{}]}}", itens.join(",")))
        }
        ("POST", "/api/simular") => {
            let texto = if corpo.trim().is_empty() {
                CENARIO_EXEMPLO_JSON
            } else {
                corpo
            };
            match cenario_de_json(texto).and_then(|c| simular(&c)) {
                Ok(resultado) => json_ok(resultado.para_json()),
                Err(e) => erro(400, &e),
            }
        }
        ("GET", _) => erro(404, "rota não encontrada"),
        _ => erro(405, "método não permitido nesta rota"),
    }
}

pub fn servir() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORTA))?;
    println!("ARA 739 · Emulador de Dispositivos em http://127.0.0.1:{PORTA} (Ctrl+C para sair)");
    servir_em(listener)
}

pub fn servir_em(listener: TcpListener) -> std::io::Result<()> {
    for conexao in listener.incoming() {
        match conexao {
            Ok(stream) => {
                // Uma thread por conexão: a página faz poucas chamadas.
                std::thread::spawn(move || {
                    let _ = atender(stream);
                });
            }
            Err(_) => continue,
        }
    }
    Ok(())
}

fn atender(mut stream: TcpStream) -> std::io::Result<()> {
    let mut buffer = Vec::with_capacity(8192);
    let mut pedaco = [0u8; 4096];
    // Lê até o fim dos cabeçalhos e depois o corpo (Content-Length).
    let cabecalho_fim;
    loop {
        let n = stream.read(&mut pedaco)?;
        if n == 0 {
            return Ok(());
        }
        buffer.extend_from_slice(&pedaco[..n]);
        if let Some(pos) = encontrar(&buffer, b"\r\n\r\n") {
            cabecalho_fim = pos + 4;
            break;
        }
        if buffer.len() > 65_536 {
            return Ok(());
        }
    }
    let cabecalho = String::from_utf8_lossy(&buffer[..cabecalho_fim]).to_string();
    let mut linhas = cabecalho.lines();
    let primeira = linhas.next().unwrap_or("");
    let mut partes = primeira.split_whitespace();
    let metodo = partes.next().unwrap_or("GET").to_string();
    let caminho = partes.next().unwrap_or("/").to_string();
    let tamanho_corpo: usize = cabecalho
        .lines()
        .find_map(|l| {
            let (nome, valor) = l.split_once(':')?;
            if nome.trim().eq_ignore_ascii_case("content-length") {
                valor.trim().parse().ok()
            } else {
                None
            }
        })
        .unwrap_or(0);
    while buffer.len() - cabecalho_fim < tamanho_corpo && buffer.len() < 1_048_576 {
        let n = stream.read(&mut pedaco)?;
        if n == 0 {
            break;
        }
        buffer.extend_from_slice(&pedaco[..n]);
    }
    let corpo = String::from_utf8_lossy(&buffer[cabecalho_fim..]).to_string();

    let resposta = responder(&metodo, &caminho, &corpo);
    let motivo = match resposta.status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        _ => "Method Not Allowed",
    };
    let saida = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\n\r\n{}",
        resposta.status,
        motivo,
        resposta.tipo,
        resposta.corpo.len(),
        resposta.corpo
    );
    stream.write_all(saida.as_bytes())?;
    stream.flush()
}

fn encontrar(haystack: &[u8], agulha: &[u8]) -> Option<usize> {
    haystack
        .windows(agulha.len())
        .position(|janela| janela == agulha)
}

const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 739 · Emulador de Dispositivos</title>
<style>
  * { box-sizing: border-box; margin: 0; }
  body { background: #191410 radial-gradient(ellipse at 50% 0%, #33261b 0%, #191410 65%);
         font-family: "Trebuchet MS", Verdana, sans-serif; color: #f4ead9;
         display: flex; justify-content: center; padding: 22px 10px 40px; }
  /* ---------- gabinete ---------- */
  .gabinete { width: min(760px, 100%); background: linear-gradient(90deg, #5d1a1a, #7c2424 12%, #7c2424 88%, #4d1414);
              border: 6px solid #2b0d0d; border-radius: 26px 26px 14px 14px;
              box-shadow: 0 30px 60px rgba(0,0,0,.65), inset 0 0 0 3px #a03a2e; padding: 0 26px 26px; }
  /* ---------- marquee luminoso ---------- */
  .marquee { margin: 0 -26px; padding: 16px 10px 12px; text-align: center;
             background: linear-gradient(#ffe9a8, #ffd23f 55%, #f0a830);
             border-bottom: 6px solid #2b0d0d; border-radius: 20px 20px 0 0; position: relative; }
  .marquee h1 { font-family: "Arial Black", Impact, sans-serif; font-size: clamp(26px, 6vw, 44px);
                letter-spacing: 2px; color: #7c1414; text-shadow: 2px 2px 0 #fff3c4; }
  .marquee p { color: #5d3a08; font-weight: bold; font-size: 14px; letter-spacing: 1px; }
  .lampadas { display: flex; justify-content: space-between; padding: 0 6px; margin-bottom: 6px; }
  .lampadas i { width: 13px; height: 13px; border-radius: 50%; background: #fff7d6;
                box-shadow: 0 0 10px 3px #ffdf6b; animation: pisca 1s steps(2) infinite; }
  .lampadas i:nth-child(even) { animation-delay: .5s; }
  @keyframes pisca { 50% { background: #c98a1b; box-shadow: none; } }
  /* ---------- tela CRT ---------- */
  .moldura { background: #17120e; border-radius: 34px; padding: 20px; margin-top: 22px;
             box-shadow: inset 0 0 0 4px #000, inset 0 0 34px #000; }
  .crt { position: relative; overflow: hidden; border-radius: 26px; min-height: 400px;
         background: #0b1f16; padding: 18px 20px;
         font-family: "Courier New", monospace; color: #9dffc4;
         box-shadow: inset 0 0 60px rgba(0,0,0,.85); }
  .crt::after { content: ""; position: absolute; inset: 0; pointer-events: none;
    background: repeating-linear-gradient(0deg, rgba(0,0,0,.22) 0 2px, transparent 2px 4px); }
  .crt .topo { display: flex; justify-content: space-between; font-size: 13px; color: #5fd68f; }
  .palco { display: flex; gap: 22px; align-items: center; margin-top: 14px; flex-wrap: wrap; }
  .aparelho { background: #10291b; border: 3px solid #9dffc4; border-radius: 14px;
              display: flex; flex-direction: column; align-items: center; justify-content: center;
              gap: 6px; transition: width .35s, height .35s; text-align: center; padding: 8px; }
  .aparelho.retrato { width: 128px; height: 250px; }
  .aparelho.paisagem { width: 250px; height: 128px; }
  .aparelho .nome { font-weight: bold; font-size: 15px; }
  .aparelho .dim { font-size: 12px; color: #5fd68f; }
  .bateria { width: 86%; height: 16px; border: 2px solid #9dffc4; border-radius: 4px; padding: 2px; }
  .bateria i { display: block; height: 100%; background: #57e389; transition: width .4s; }
  .bateria.baixa i { background: #ff5a4e; }
  .medidores { flex: 1; min-width: 240px; font-size: 14px; line-height: 1.85; }
  .medidores b { color: #eafff1; }
  .medidores .rot { color: #5fd68f; }
  .log { margin-top: 14px; font-size: 12.5px; color: #6fce97; border-top: 1px dashed #2c5c40;
         padding-top: 8px; white-space: pre-wrap; max-height: 96px; overflow: hidden; }
  /* ---------- painel de controle ---------- */
  .painel { margin-top: 22px; background: linear-gradient(#3d2c1e, #2a1e13);
            border: 4px solid #171008; border-radius: 16px; padding: 18px 20px 14px;
            display: flex; gap: 26px; align-items: flex-end; flex-wrap: wrap;
            box-shadow: inset 0 2px 0 #6b4e2e; }
  .joystick { text-align: center; }
  .haste { width: 12px; height: 62px; margin: 0 auto; background: linear-gradient(90deg, #888, #ddd, #777);
           border-radius: 6px; position: relative; }
  .bola { width: 46px; height: 46px; border-radius: 50%; margin: 0 auto -8px; cursor: pointer;
          background: radial-gradient(circle at 32% 28%, #ff9a8a, #d92b1f 55%, #7c0f08);
          box-shadow: 0 5px 10px rgba(0,0,0,.6); border: none; }
  .bola:active { transform: translateY(3px); }
  .base { width: 84px; height: 16px; background: #171008; border-radius: 50%; margin: -4px auto 0; }
  .legenda { font-size: 11px; letter-spacing: 1px; color: #c9b8a3; margin-top: 8px; text-transform: uppercase; }
  .botoes { display: flex; gap: 18px; flex: 1; justify-content: center; flex-wrap: wrap; }
  .botao { text-align: center; background: none; border: none; cursor: pointer; color: inherit; }
  .botao i { display: block; width: 62px; height: 62px; border-radius: 50%; margin: 0 auto;
             border: 4px solid rgba(0,0,0,.45); box-shadow: 0 6px 0 rgba(0,0,0,.55), inset 0 -8px 14px rgba(0,0,0,.35), inset 0 6px 10px rgba(255,255,255,.35); }
  .botao:active i { transform: translateY(5px); box-shadow: 0 1px 0 rgba(0,0,0,.55); }
  .botao.azul i { background: #1f6fd9; } .botao.verde i { background: #1fae54; }
  .botao.amarelo i { background: #f2b705; } .botao.rosa i { background: #e0457b; }
  /* ---------- coin slot ---------- */
  .moedeiro { background: linear-gradient(#cfd4d8, #8d949a); border: 3px solid #4c5257; border-radius: 10px;
              padding: 10px 12px; text-align: center; color: #22262a; width: 118px; }
  .moedeiro .fenda { width: 8px; height: 44px; background: #14161a; border-radius: 4px; margin: 4px auto;
                     box-shadow: inset 0 0 4px #000; }
  .moedeiro .fichas { font-family: "Courier New", monospace; font-weight: bold; font-size: 15px; }
  .moedeiro button { margin-top: 6px; background: #7c1414; color: #ffe9a8; border: none; border-radius: 6px;
                     padding: 6px 10px; font-weight: bold; cursor: pointer; }
  .rodape { text-align: center; margin-top: 18px; font-size: 12.5px; color: #e8c9a8; }
  select { background: #17120e; color: #9dffc4; border: 2px solid #2c5c40; border-radius: 6px;
           font-family: "Courier New", monospace; padding: 3px 6px; }
</style>
</head>
<body>
<main class="gabinete">
  <header class="marquee">
    <div class="lampadas" aria-hidden="true"><i></i><i></i><i></i><i></i><i></i><i></i><i></i><i></i><i></i><i></i><i></i><i></i></div>
    <h1>ARA 739</h1>
    <p>EMULADOR DE DISPOSITIVOS · TESTE SEM HARDWARE</p>
  </header>

  <section class="moldura">
    <div class="crt">
      <div class="topo">
        <span>CRÉDITOS <b id="creditos">3</b></span>
        <label>APARELHO
          <select id="dispositivo">
            <option value="aurora-x1">Aurora X1 (celular)</option>
            <option value="brisa-mini">Brisa Mini (celular)</option>
            <option value="laje-10">Laje 10 (tablet)</option>
            <option value="quadro-8">Quadro 8 (tablet)</option>
          </select>
        </label>
        <span>TEMPO <b id="tempo">0s</b></span>
      </div>
      <div class="palco">
        <div class="aparelho retrato" id="aparelho">
          <div class="nome" id="nome">Aurora X1</div>
          <div class="dim" id="dim">1080×2400 · retrato</div>
          <div class="bateria" id="bateria-caixa"><i id="bateria" style="width:100%"></i></div>
          <div id="bateria-pct">100%</div>
        </div>
        <div class="medidores">
          <div><span class="rot">REDE</span> <b id="rede">wifi</b> · latência <b id="latencia">—</b> · perda <b id="perda">—</b></div>
          <div><span class="rot">BRILHO</span> <b id="brilho">60%</b> · <span class="rot">CARGA CPU</span> <b id="carga">30%</b></div>
          <div><span class="rot">CPU</span> <b id="cpu">—</b> · <span class="rot">MEMÓRIA</span> <b id="memoria">—</b></div>
          <div><span class="rot">ACELERÔMETRO</span> <b id="acel">—</b></div>
          <div><span class="rot">GPS</span> <b id="gps">—</b></div>
          <div><span class="rot">CORRENTE</span> <b id="corrente">—</b></div>
        </div>
      </div>
      <div class="log" id="log">INSIRA A FICHA E APERTE O BOTÃO VERDE PARA RODAR 60s DE SIMULAÇÃO.
Mesma semente (739), mesmo resultado — sempre.</div>
    </div>
  </section>

  <section class="painel">
    <div class="joystick">
      <button class="bola" id="joy" title="Joystick: sobe o brilho e a carga" aria-label="Joystick: aumentar brilho e carga"></button>
      <div class="haste"></div><div class="base"></div>
      <div class="legenda">joystick<br>brilho + carga</div>
    </div>
    <div class="botoes">
      <button class="botao azul" id="btn-girar"><i></i><span class="legenda">girar<br>orientação</span></button>
      <button class="botao rosa" id="btn-rede"><i></i><span class="legenda">trocar<br>rede</span></button>
      <button class="botao verde" id="btn-tempo"><i></i><span class="legenda">rodar<br>+60 segundos</span></button>
      <button class="botao amarelo" id="btn-demo"><i></i><span class="legenda">cenário<br>de exemplo</span></button>
    </div>
    <div class="moedeiro">
      <div style="font-weight:bold; font-size:12px;">25¢</div>
      <div class="fenda"></div>
      <div class="fichas" id="fichas">FICHAS: 3</div>
      <button id="btn-ficha">inserir ficha</button>
    </div>
  </section>
  <p class="rodape">Tudo roda na sua máquina, em 127.0.0.1:7390 — nenhum dado sai daqui. API: GET /api/health · GET /api/demo · POST /api/simular</p>
</main>
<script>
const estado = { fichas: 3, rede: "wifi", orientacao: "retrato", brilho: 60, carga: 30, passos: [] };
const $ = id => document.getElementById(id);
const redes = ["wifi", "4g", "offline"];

function mostrarFichas() { $("fichas").textContent = "FICHAS: " + estado.fichas; $("creditos").textContent = estado.fichas; }
function log(msg) { $("log").textContent = msg; }

async function simular() {
  const cenario = { dispositivo: $("dispositivo").value, semente: 739, bateria_inicial_pct: 100, passos: estado.passos };
  const resp = await fetch("/api/simular", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(cenario) });
  const dados = await resp.json();
  if (!resp.ok) { log("ERRO: " + (dados.erro || resp.status)); return; }
  const r = dados.linha_do_tempo[dados.linha_do_tempo.length - 1];
  $("aparelho").className = "aparelho " + r.orientacao;
  $("nome").textContent = dados.dispositivo.nome;
  $("dim").textContent = r.largura_px + "×" + r.altura_px + " · " + r.orientacao;
  $("bateria").style.width = r.bateria_pct + "%";
  $("bateria-caixa").className = "bateria" + (r.bateria_pct < 20 ? " baixa" : "");
  $("bateria-pct").textContent = r.bateria_pct.toFixed(1) + "%";
  $("tempo").textContent = r.tempo_s + "s";
  $("rede").textContent = r.rede;
  $("latencia").textContent = r.latencia_ms === null ? "sem resposta" : r.latencia_ms.toFixed(0) + " ms";
  $("perda").textContent = r.perda_pct.toFixed(1) + "%";
  $("cpu").textContent = r.cpu_pct.toFixed(0) + "%";
  $("memoria").textContent = r.memoria_usada_mb + " MB";
  const a = r.sensores.acelerometro;
  $("acel").textContent = a.map(v => v.toFixed(2)).join(", ") + " m/s²";
  $("gps").textContent = r.sensores.latitude.toFixed(5) + ", " + r.sensores.longitude.toFixed(5) + " (±" + r.sensores.precisao_gps_m.toFixed(0) + " m)";
  $("corrente").textContent = r.corrente_ma.toFixed(0) + " mA";
  log(r.rotulo + " → bateria " + r.bateria_pct.toFixed(2) + "% após " + r.tempo_s + "s · consumo total " +
      dados.resumo.consumo_mah.toFixed(0) + " mAh · " + dados.resumo.giros + " giro(s) · " + dados.resumo.trocas_de_rede + " troca(s) de rede");
}

$("btn-ficha").onclick = () => { estado.fichas++; mostrarFichas(); log("FICHA INSERIDA. Créditos: " + estado.fichas); };
$("btn-girar").onclick = () => {
  estado.orientacao = estado.orientacao === "retrato" ? "paisagem" : "retrato";
  log("ORIENTAÇÃO PREPARADA: " + estado.orientacao + " — aperte o verde para aplicar por 60s.");
};
$("btn-rede").onclick = () => {
  estado.rede = redes[(redes.indexOf(estado.rede) + 1) % redes.length];
  $("rede").textContent = estado.rede;
  log("REDE PREPARADA: " + estado.rede + " — aperte o verde para aplicar por 60s.");
};
$("joy").onclick = () => {
  estado.brilho = estado.brilho >= 100 ? 30 : estado.brilho + 10;
  estado.carga = estado.carga >= 95 ? 20 : estado.carga + 15;
  $("brilho").textContent = estado.brilho + "%";
  $("carga").textContent = estado.carga + "%";
  log("JOYSTICK: brilho " + estado.brilho + "% · carga de CPU " + estado.carga + "% no próximo passo.");
};
$("btn-tempo").onclick = async () => {
  if (estado.fichas <= 0) { log("SEM FICHAS! Insira uma ficha no moedeiro."); return; }
  estado.fichas--; mostrarFichas();
  estado.passos.push({ rotulo: estado.rede + " em " + estado.orientacao, segundos: 60, rede: estado.rede,
                       orientacao: estado.orientacao, brilho_pct: estado.brilho, carga_cpu_pct: estado.carga });
  await simular();
};
$("btn-demo").onclick = async () => {
  const resp = await fetch("/api/demo");
  const dados = await resp.json();
  estado.passos = [];
  log("CENÁRIO DE EXEMPLO: " + dados.resumo.duracao_total_s + "s · bateria " +
      dados.resumo.bateria_inicial_pct.toFixed(0) + "% → " + dados.resumo.bateria_final_pct.toFixed(1) +
      "% · latência média " + dados.resumo.latencia_media_ms.toFixed(0) + " ms. Aperte o verde para jogar o seu.");
};
$("dispositivo").onchange = () => { estado.passos = []; log("APARELHO TROCADO. Linha do tempo zerada."); };
mostrarFichas();
</script>
</body>
</html>
"##;

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn health_responde_o_contrato() {
        let r = responder("GET", "/api/health", "");
        assert_eq!(r.status, 200);
        assert!(r.corpo.contains("\"ok\":true"));
        assert!(r.corpo.contains("\"agente\":\"ara739\""));
        assert!(r.corpo.contains("\"porta\":7390"));
    }

    #[test]
    fn pagina_e_o_gabinete_arcade() {
        let r = responder("GET", "/", "");
        assert_eq!(r.status, 200);
        assert!(r.corpo.contains("marquee"));
        assert!(r.corpo.contains("moedeiro"));
        assert!(r.corpo.contains("joystick"));
        assert!(!r.corpo.contains("http://cdn"));
        assert!(!r.corpo.contains("https://"));
    }

    #[test]
    fn post_simular_com_e_sem_corpo() {
        let vazio = responder("POST", "/api/simular", "");
        assert_eq!(vazio.status, 200);
        assert!(vazio.corpo.contains("linha_do_tempo"));
        let custom = responder(
            "POST",
            "/api/simular",
            r#"{"dispositivo":"laje-10","semente":5,"passos":[{"segundos":30,"rede":"offline"}]}"#,
        );
        assert_eq!(custom.status, 200);
        assert!(custom.corpo.contains("Laje 10"));
        let ruim = responder("POST", "/api/simular", "{quebrado");
        assert_eq!(ruim.status, 400);
    }

    #[test]
    fn rotas_desconhecidas() {
        assert_eq!(responder("GET", "/nada", "").status, 404);
        assert_eq!(responder("DELETE", "/api/demo", "").status, 405);
    }
}
