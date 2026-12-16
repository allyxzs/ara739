use ara739::grafico::grafico_svg;
use ara739::nucleo::{cenario_de_json, demo, simular, CENARIO_EXEMPLO_JSON};
use ara739::web::responder;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

#[test]
fn demo_e_deterministica_e_bateria_so_cai() {
    let a = demo();
    let b = demo();
    assert_eq!(a.para_texto(), b.para_texto());
    let mut anterior = a.resumo.bateria_inicial_pct;
    for r in &a.linha_do_tempo {
        assert!(r.bateria_pct < anterior, "bateria deveria drenar a cada passo");
        anterior = r.bateria_pct;
    }
    assert_eq!(a.resumo.duracao_total_s, 1260);
    assert!(!a.resumo.desligou);
}

#[test]
fn exemplo_do_repositorio_bate_com_a_demo() {
    let caminho = concat!(env!("CARGO_MANIFEST_DIR"), "/exemplo/cenario.json");
    let texto = std::fs::read_to_string(caminho).expect("exemplo/cenario.json existe");
    let do_arquivo = simular(&cenario_de_json(&texto).unwrap()).unwrap();
    let embutido = simular(&cenario_de_json(CENARIO_EXEMPLO_JSON).unwrap()).unwrap();
    assert_eq!(do_arquivo, embutido);
}

#[test]
fn grafico_bate_com_o_arquivo_publicado() {
    let caminho = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/grafico.svg");
    let publicado = std::fs::read_to_string(caminho).expect("assets/grafico.svg existe");
    assert_eq!(publicado, grafico_svg());
}

#[test]
fn api_health_demo_e_simular() {
    let health = responder("GET", "/api/health", "");
    assert_eq!(health.status, 200);
    assert_eq!(
        health.corpo,
        "{\"ok\":true,\"agente\":\"ara739\",\"porta\":7390,\"versao\":\"1.0.0\"}"
    );
    let demo_api = responder("GET", "/api/demo", "");
    assert_eq!(demo_api.corpo, demo().para_json());
    let post = responder("POST", "/api/simular", CENARIO_EXEMPLO_JSON);
    assert_eq!(post.status, 200);
    assert_eq!(post.corpo, demo().para_json());
    let aparelhos = responder("GET", "/api/dispositivos", "");
    assert!(aparelhos.corpo.contains("laje-10"));
}

#[test]
fn pagina_arcade_sem_rede_externa() {
    let pagina = responder("GET", "/", "");
    assert_eq!(pagina.status, 200);
    for marca in ["ARA 739", "marquee", "crt", "joystick", "moedeiro", "/api/simular"] {
        assert!(pagina.corpo.contains(marca), "página sem {marca}");
    }
    assert!(!pagina.corpo.contains("src=\"http"));
    assert!(!pagina.corpo.contains("href=\"http"));
}

#[test]
fn servidor_real_em_porta_efemera() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let _ = ara739::web::servir_em(listener);
    });

    let pedir = |requisicao: &str| -> String {
        let mut stream = TcpStream::connect(("127.0.0.1", porta)).unwrap();
        stream.write_all(requisicao.as_bytes()).unwrap();
        let mut resposta = String::new();
        stream.read_to_string(&mut resposta).unwrap();
        resposta
    };

    let health = pedir("GET /api/health HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    assert!(health.contains("200 OK"), "{health}");
    assert!(health.contains("\"agente\":\"ara739\""));

    let corpo = r#"{"dispositivo":"quadro-8","semente":3,"passos":[{"segundos":60,"rede":"4g","orientacao":"paisagem"}]}"#;
    let post = pedir(&format!(
        "POST /api/simular HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
        corpo.len(),
        corpo
    ));
    assert!(post.contains("200 OK"), "{post}");
    assert!(post.contains("Quadro 8"));
    assert!(post.contains("\"largura_px\":1920"));

    let pagina = pedir("GET / HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    assert!(pagina.contains("EMULADOR DE DISPOSITIVOS"));
}
