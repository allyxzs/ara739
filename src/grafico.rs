//! Gráfico SVG determinístico gerado pelo próprio código:
//! curva da bateria ao longo do cenário de demonstração + latência por passo.

use crate::nucleo::{demo, Rede};

fn escapar_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub fn grafico_svg() -> String {
    let resultado = demo();
    let largura = 880.0;
    let altura = 460.0;
    let (x0, y0, x1, y1) = (70.0, 60.0, 840.0, 380.0);
    let tempo_max = resultado.resumo.duracao_total_s as f64;
    let x_de = |t: f64| x0 + (x1 - x0) * t / tempo_max;
    let y_de = |pct: f64| y1 - (y1 - y0) * pct / 100.0;

    let mut pontos = format!(
        "{:.1},{:.1}",
        x_de(0.0),
        y_de(resultado.resumo.bateria_inicial_pct)
    );
    for r in &resultado.linha_do_tempo {
        pontos.push_str(&format!(" {:.1},{:.1}", x_de(r.tempo_s as f64), y_de(r.bateria_pct)));
    }

    let mut svg = String::new();
    svg.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{largura}\" height=\"{altura}\" viewBox=\"0 0 {largura} {altura}\" role=\"img\" aria-label=\"Bateria do dispositivo virtual ao longo do cenário\">\n"
    ));
    svg.push_str("<rect width=\"880\" height=\"460\" fill=\"#14100d\"/>\n");
    svg.push_str("<text x=\"70\" y=\"34\" font-family=\"monospace\" font-size=\"19\" fill=\"#ffd23f\">ARA 739 · bateria do Aurora X1 no cenário de demonstração</text>\n");
    // Grade horizontal a cada 25%.
    for pct in [0, 25, 50, 75, 100] {
        let y = y_de(pct as f64);
        svg.push_str(&format!(
            "<line x1=\"{x0}\" y1=\"{y:.1}\" x2=\"{x1}\" y2=\"{y:.1}\" stroke=\"#3a2f26\" stroke-width=\"1\"/>\n<text x=\"{} \" y=\"{:.1}\" font-family=\"monospace\" font-size=\"12\" fill=\"#c9b8a3\" text-anchor=\"end\">{pct}%</text>\n",
            x0 - 8.0,
            y + 4.0
        ));
    }
    // Barras de latência (escala própria, teto de 120 ms) atrás da curva.
    let passo_x = (x1 - x0) / resultado.linha_do_tempo.len() as f64;
    for (i, r) in resultado.linha_do_tempo.iter().enumerate() {
        let bx = x0 + passo_x * i as f64 + passo_x * 0.22;
        let bw = passo_x * 0.56;
        match r.latencia_ms {
            Some(lat) => {
                let bh = (y1 - y0) * (lat.min(120.0) / 120.0) * 0.55;
                let cor = match r.rede {
                    Rede::Wifi => "#2ec4b6",
                    Rede::QuatroG => "#ff8c42",
                    Rede::Offline => "#e63946",
                };
                svg.push_str(&format!(
                    "<rect x=\"{bx:.1}\" y=\"{:.1}\" width=\"{bw:.1}\" height=\"{bh:.1}\" fill=\"{cor}\" opacity=\"0.75\"/>\n",
                    y1 - bh
                ));
                svg.push_str(&format!(
                    "<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"monospace\" font-size=\"12\" fill=\"#f4ead9\" text-anchor=\"middle\">{lat:.0} ms</text>\n",
                    bx + bw / 2.0,
                    y1 - bh - 6.0
                ));
            }
            None => {
                svg.push_str(&format!(
                    "<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"monospace\" font-size=\"12\" fill=\"#e63946\" text-anchor=\"middle\">offline</text>\n",
                    bx + bw / 2.0,
                    y1 - 8.0
                ));
            }
        }
        svg.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"monospace\" font-size=\"11\" fill=\"#c9b8a3\" text-anchor=\"middle\">{}s</text>\n",
            bx + bw / 2.0,
            y1 + 20.0,
            r.tempo_s
        ));
        svg.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"monospace\" font-size=\"11\" fill=\"#8f7f6d\" text-anchor=\"middle\">{}</text>\n",
            bx + bw / 2.0,
            y1 + 38.0,
            escapar_xml(&r.rotulo)
        ));
    }
    svg.push_str(&format!(
        "<polyline points=\"{pontos}\" fill=\"none\" stroke=\"#ffd23f\" stroke-width=\"3\" stroke-linejoin=\"round\"/>\n"
    ));
    for r in &resultado.linha_do_tempo {
        svg.push_str(&format!(
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"4.5\" fill=\"#14100d\" stroke=\"#ffd23f\" stroke-width=\"2.5\"/>\n",
            x_de(r.tempo_s as f64),
            y_de(r.bateria_pct)
        ));
    }
    svg.push_str(&format!(
        "<text x=\"70\" y=\"448\" font-family=\"monospace\" font-size=\"12\" fill=\"#8f7f6d\">linha amarela: bateria (%) · barras: latência por passo (verde Wi-Fi, laranja 4G) · semente {} · determinístico</text>\n",
        resultado.semente
    ));
    svg.push_str("</svg>\n");
    svg
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn grafico_e_deterministico_e_completo() {
        let a = grafico_svg();
        assert_eq!(a, grafico_svg());
        assert!(a.starts_with("<svg"));
        assert!(a.contains("polyline"));
        assert!(a.contains("offline"));
        assert!(a.contains("ARA 739"));
    }
}
