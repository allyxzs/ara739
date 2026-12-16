//! Núcleo do ARA 739 — Emulador de Dispositivos.
//!
//! Perfis de celulares e tablets virtuais e uma simulação determinística
//! por passos de tempo: bateria drenando conforme tela/rede/CPU, sensores
//! (acelerômetro, giroscópio, GPS) com pseudoaleatoriedade de semente fixa,
//! rede (Wi-Fi/4G/offline) com latência e perda, orientação que troca as
//! dimensões da tela e memória em uso. Mesma semente + mesmo cenário =
//! linha do tempo idêntica, sempre. Nada aqui toca rede ou disco.

use crate::json::{self, Valor};

pub const DATA_REFERENCIA: &str = "2026-12-16";

// ---------------------------------------------------------------- perfis

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tipo {
    Celular,
    Tablet,
}

impl Tipo {
    pub fn rotulo(&self) -> &'static str {
        match self {
            Tipo::Celular => "celular",
            Tipo::Tablet => "tablet",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Dispositivo {
    pub id: &'static str,
    pub nome: &'static str,
    pub tipo: Tipo,
    pub largura_px: u32,
    pub altura_px: u32,
    pub densidade_dpi: u32,
    pub sistema: &'static str,
    pub ram_mb: u32,
    pub bateria_mah: u32,
    pub nucleos: u32,
}

impl Dispositivo {
    /// Fator de área da tela: tablet aceso gasta mais que celular.
    fn fator_tela(&self) -> f64 {
        match self.tipo {
            Tipo::Celular => 1.0,
            Tipo::Tablet => 1.7,
        }
    }
    pub fn para_json(&self) -> String {
        format!(
            "{{\"id\":\"{}\",\"nome\":\"{}\",\"tipo\":\"{}\",\"largura_px\":{},\"altura_px\":{},\"densidade_dpi\":{},\"sistema\":\"{}\",\"ram_mb\":{},\"bateria_mah\":{},\"nucleos\":{}}}",
            self.id,
            json::escapar(self.nome),
            self.tipo.rotulo(),
            self.largura_px,
            self.altura_px,
            self.densidade_dpi,
            json::escapar(self.sistema),
            self.ram_mb,
            self.bateria_mah,
            self.nucleos
        )
    }
}

pub fn catalogo() -> Vec<Dispositivo> {
    vec![
        Dispositivo {
            id: "aurora-x1",
            nome: "Aurora X1",
            tipo: Tipo::Celular,
            largura_px: 1080,
            altura_px: 2400,
            densidade_dpi: 420,
            sistema: "Android 15 (virtual)",
            ram_mb: 8192,
            bateria_mah: 5000,
            nucleos: 8,
        },
        Dispositivo {
            id: "brisa-mini",
            nome: "Brisa Mini",
            tipo: Tipo::Celular,
            largura_px: 720,
            altura_px: 1600,
            densidade_dpi: 300,
            sistema: "Android 14 (virtual)",
            ram_mb: 4096,
            bateria_mah: 3800,
            nucleos: 6,
        },
        Dispositivo {
            id: "laje-10",
            nome: "Laje 10",
            tipo: Tipo::Tablet,
            largura_px: 1600,
            altura_px: 2560,
            densidade_dpi: 280,
            sistema: "Android 15 (virtual)",
            ram_mb: 8192,
            bateria_mah: 8600,
            nucleos: 8,
        },
        Dispositivo {
            id: "quadro-8",
            nome: "Quadro 8",
            tipo: Tipo::Tablet,
            largura_px: 1200,
            altura_px: 1920,
            densidade_dpi: 240,
            sistema: "Linux móvel (virtual)",
            ram_mb: 6144,
            bateria_mah: 6400,
            nucleos: 6,
        },
    ]
}

pub fn buscar_dispositivo(id: &str) -> Option<Dispositivo> {
    catalogo().into_iter().find(|d| d.id == id)
}

// ---------------------------------------------------------------- estado

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rede {
    Wifi,
    QuatroG,
    Offline,
}

impl Rede {
    pub fn rotulo(&self) -> &'static str {
        match self {
            Rede::Wifi => "wifi",
            Rede::QuatroG => "4g",
            Rede::Offline => "offline",
        }
    }
    pub fn de_texto(s: &str) -> Result<Rede, String> {
        match s.to_ascii_lowercase().as_str() {
            "wifi" | "wi-fi" => Ok(Rede::Wifi),
            "4g" | "movel" | "móvel" => Ok(Rede::QuatroG),
            "offline" | "aviao" | "avião" => Ok(Rede::Offline),
            outro => Err(format!(
                "rede desconhecida: '{outro}' (use wifi, 4g ou offline)"
            )),
        }
    }
    /// Corrente média do rádio em mA.
    fn corrente_ma(&self) -> f64 {
        match self {
            Rede::Wifi => 45.0,
            Rede::QuatroG => 125.0,
            Rede::Offline => 4.0,
        }
    }
    fn latencia_base_ms(&self) -> Option<f64> {
        match self {
            Rede::Wifi => Some(18.0),
            Rede::QuatroG => Some(86.0),
            Rede::Offline => None,
        }
    }
    fn perda_base_pct(&self) -> f64 {
        match self {
            Rede::Wifi => 0.2,
            Rede::QuatroG => 1.6,
            Rede::Offline => 100.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Orientacao {
    Retrato,
    Paisagem,
}

impl Orientacao {
    pub fn rotulo(&self) -> &'static str {
        match self {
            Orientacao::Retrato => "retrato",
            Orientacao::Paisagem => "paisagem",
        }
    }
    pub fn de_texto(s: &str) -> Result<Orientacao, String> {
        match s.to_ascii_lowercase().as_str() {
            "retrato" | "vertical" => Ok(Orientacao::Retrato),
            "paisagem" | "horizontal" => Ok(Orientacao::Paisagem),
            outro => Err(format!(
                "orientação desconhecida: '{outro}' (use retrato ou paisagem)"
            )),
        }
    }
    pub fn girar(&self) -> Orientacao {
        match self {
            Orientacao::Retrato => Orientacao::Paisagem,
            Orientacao::Paisagem => Orientacao::Retrato,
        }
    }
}

/// Gerador pseudoaleatório xorshift64* — determinístico por semente.
#[derive(Debug, Clone)]
pub struct Aleatorio {
    estado: u64,
}

impl Aleatorio {
    pub fn novo(semente: u64) -> Self {
        // Semente 0 travaria o xorshift; desloca para um valor fixo.
        Aleatorio {
            estado: if semente == 0 {
                0x9E37_79B9_7F4A_7C15
            } else {
                semente
            },
        }
    }
    pub fn proximo_u64(&mut self) -> u64 {
        let mut x = self.estado;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.estado = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    /// Uniforme em [0, 1).
    pub fn fracao(&mut self) -> f64 {
        (self.proximo_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
    /// Uniforme em [-amplitude, +amplitude).
    pub fn ruido(&mut self, amplitude: f64) -> f64 {
        (self.fracao() * 2.0 - 1.0) * amplitude
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sensores {
    pub acelerometro: [f64; 3], // m/s²
    pub giroscopio: [f64; 3],   // rad/s
    pub latitude: f64,
    pub longitude: f64,
    pub precisao_gps_m: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Registro {
    pub passo: usize,
    pub rotulo: String,
    pub tempo_s: u64,
    pub bateria_pct: f64,
    pub bateria_mah_restante: f64,
    pub corrente_ma: f64,
    pub rede: Rede,
    pub latencia_ms: Option<f64>,
    pub perda_pct: f64,
    pub orientacao: Orientacao,
    pub largura_px: u32,
    pub altura_px: u32,
    pub brilho_pct: u32,
    pub cpu_pct: f64,
    pub memoria_usada_mb: u32,
    pub sensores: Sensores,
}

impl Registro {
    pub fn para_json(&self) -> String {
        let latencia = match self.latencia_ms {
            Some(v) => format!("{v:.1}"),
            None => "null".to_string(),
        };
        format!(
            "{{\"passo\":{},\"rotulo\":\"{}\",\"tempo_s\":{},\"bateria_pct\":{:.2},\"bateria_mah_restante\":{:.1},\"corrente_ma\":{:.1},\"rede\":\"{}\",\"latencia_ms\":{},\"perda_pct\":{:.2},\"orientacao\":\"{}\",\"largura_px\":{},\"altura_px\":{},\"brilho_pct\":{},\"cpu_pct\":{:.1},\"memoria_usada_mb\":{},\"sensores\":{{\"acelerometro\":[{:.3},{:.3},{:.3}],\"giroscopio\":[{:.3},{:.3},{:.3}],\"latitude\":{:.6},\"longitude\":{:.6},\"precisao_gps_m\":{:.1}}}}}",
            self.passo,
            json::escapar(&self.rotulo),
            self.tempo_s,
            self.bateria_pct,
            self.bateria_mah_restante,
            self.corrente_ma,
            self.rede.rotulo(),
            latencia,
            self.perda_pct,
            self.orientacao.rotulo(),
            self.largura_px,
            self.altura_px,
            self.brilho_pct,
            self.cpu_pct,
            self.memoria_usada_mb,
            self.sensores.acelerometro[0],
            self.sensores.acelerometro[1],
            self.sensores.acelerometro[2],
            self.sensores.giroscopio[0],
            self.sensores.giroscopio[1],
            self.sensores.giroscopio[2],
            self.sensores.latitude,
            self.sensores.longitude,
            self.sensores.precisao_gps_m,
        )
    }
}

/// Um passo do cenário: quanto tempo passa e em que condições.
#[derive(Debug, Clone, PartialEq)]
pub struct Passo {
    pub rotulo: String,
    pub segundos: u64,
    pub rede: Rede,
    pub orientacao: Orientacao,
    pub brilho_pct: u32,
    pub carga_cpu_pct: u32,
}

impl Default for Passo {
    fn default() -> Self {
        Passo {
            rotulo: "passo".to_string(),
            segundos: 60,
            rede: Rede::Wifi,
            orientacao: Orientacao::Retrato,
            brilho_pct: 60,
            carga_cpu_pct: 25,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cenario {
    pub dispositivo_id: String,
    pub semente: u64,
    pub bateria_inicial_pct: f64,
    pub passos: Vec<Passo>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Resumo {
    pub duracao_total_s: u64,
    pub bateria_inicial_pct: f64,
    pub bateria_final_pct: f64,
    pub consumo_mah: f64,
    pub latencia_media_ms: Option<f64>,
    pub giros: usize,
    pub trocas_de_rede: usize,
    pub desligou: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Resultado {
    pub dispositivo: Dispositivo,
    pub semente: u64,
    pub linha_do_tempo: Vec<Registro>,
    pub resumo: Resumo,
}

impl Resultado {
    pub fn para_json(&self) -> String {
        let registros: Vec<String> = self.linha_do_tempo.iter().map(|r| r.para_json()).collect();
        let latencia = match self.resumo.latencia_media_ms {
            Some(v) => format!("{v:.1}"),
            None => "null".to_string(),
        };
        format!(
            "{{\"agente\":\"ara739\",\"dispositivo\":{},\"semente\":{},\"linha_do_tempo\":[{}],\"resumo\":{{\"duracao_total_s\":{},\"bateria_inicial_pct\":{:.2},\"bateria_final_pct\":{:.2},\"consumo_mah\":{:.1},\"latencia_media_ms\":{},\"giros\":{},\"trocas_de_rede\":{},\"desligou\":{}}}}}",
            self.dispositivo.para_json(),
            self.semente,
            registros.join(","),
            self.resumo.duracao_total_s,
            self.resumo.bateria_inicial_pct,
            self.resumo.bateria_final_pct,
            self.resumo.consumo_mah,
            latencia,
            self.resumo.giros,
            self.resumo.trocas_de_rede,
            self.resumo.desligou,
        )
    }

    pub fn para_texto(&self) -> String {
        let d = &self.dispositivo;
        let mut out = format!(
            "ARA 739 · Emulador de Dispositivos — {} ({}, {}×{} @ {} dpi, {} MB RAM, {} mAh)\nSemente {} · referência {}\n\n",
            d.nome,
            d.tipo.rotulo(),
            d.largura_px,
            d.altura_px,
            d.densidade_dpi,
            d.ram_mb,
            d.bateria_mah,
            self.semente,
            DATA_REFERENCIA
        );
        out.push_str("tempo  passo                         bateria  rede     latência  tela        CPU   memória\n");
        for r in &self.linha_do_tempo {
            let lat = match r.latencia_ms {
                Some(v) => format!("{v:>6.0} ms"),
                None => "     —   ".to_string(),
            };
            out.push_str(&format!(
                "{:>4}s  {:<28}  {:>5.1}%  {:<7}  {}  {:>4}×{:<4}  {:>4.0}%  {:>5} MB\n",
                r.tempo_s,
                truncar(&r.rotulo, 28),
                r.bateria_pct,
                r.rede.rotulo(),
                lat,
                r.largura_px,
                r.altura_px,
                r.cpu_pct,
                r.memoria_usada_mb
            ));
        }
        let lat = match self.resumo.latencia_media_ms {
            Some(v) => format!("{v:.0} ms"),
            None => "sem rede".to_string(),
        };
        out.push_str(&format!(
            "\nResumo: {}s simulados · bateria {:.1}% → {:.1}% (consumo de {:.0} mAh) · latência média {} · {} giro(s) · {} troca(s) de rede{}\n",
            self.resumo.duracao_total_s,
            self.resumo.bateria_inicial_pct,
            self.resumo.bateria_final_pct,
            self.resumo.consumo_mah,
            lat,
            self.resumo.giros,
            self.resumo.trocas_de_rede,
            if self.resumo.desligou {
                " · o aparelho DESLIGOU no caminho"
            } else {
                ""
            }
        ));
        out
    }
}

fn truncar(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut t: String = s.chars().take(max - 1).collect();
        t.push('…');
        t
    }
}

// ---------------------------------------------------------------- simulação

/// Corrente total (mA) de um passo: tela + rádio + CPU + base do sistema.
pub fn corrente_ma(d: &Dispositivo, passo: &Passo) -> f64 {
    let tela = (55.0 + passo.brilho_pct as f64 * 2.1) * d.fator_tela();
    let cpu = passo.carga_cpu_pct as f64 * 2.6 * (d.nucleos as f64 / 8.0);
    let base = 28.0;
    tela + passo.rede.corrente_ma() + cpu + base
}

pub fn simular(cenario: &Cenario) -> Result<Resultado, String> {
    let dispositivo = buscar_dispositivo(&cenario.dispositivo_id).ok_or_else(|| {
        let ids: Vec<&str> = catalogo().iter().map(|d| d.id).collect();
        format!(
            "dispositivo desconhecido: '{}' (catálogo: {})",
            cenario.dispositivo_id,
            ids.join(", ")
        )
    })?;
    if cenario.passos.is_empty() {
        return Err("cenário sem passos: adicione ao menos um passo".to_string());
    }
    if !(0.0..=100.0).contains(&cenario.bateria_inicial_pct) {
        return Err("bateria_inicial_pct precisa estar entre 0 e 100".to_string());
    }

    let capacidade = dispositivo.bateria_mah as f64;
    let mut restante_mah = capacidade * cenario.bateria_inicial_pct / 100.0;
    let mut rng = Aleatorio::novo(cenario.semente);
    let mut tempo_s: u64 = 0;
    let mut latitude = -23.550_520;
    let mut longitude = -46.633_308;
    let mut linha = Vec::new();
    let mut latencias: Vec<f64> = Vec::new();
    let mut giros = 0usize;
    let mut trocas = 0usize;
    let mut anterior: Option<&Passo> = None;
    let mut desligou = false;

    for (i, passo) in cenario.passos.iter().enumerate() {
        if passo.brilho_pct > 100 || passo.carga_cpu_pct > 100 {
            return Err(format!(
                "passo {}: brilho_pct e carga_cpu_pct vão de 0 a 100",
                i + 1
            ));
        }
        if let Some(ant) = anterior {
            if ant.orientacao != passo.orientacao {
                giros += 1;
            }
            if ant.rede != passo.rede {
                trocas += 1;
            }
        }
        tempo_s += passo.segundos;
        let corrente = corrente_ma(&dispositivo, passo);
        let gasto = corrente * passo.segundos as f64 / 3600.0;
        restante_mah = (restante_mah - gasto).max(0.0);
        if restante_mah <= 0.0 {
            desligou = true;
        }

        // Rede: latência com jitter da semente; offline não responde.
        let (latencia_ms, perda_pct) = match passo.rede.latencia_base_ms() {
            Some(base) => {
                let lat = (base + rng.ruido(base * 0.35)).max(1.0);
                latencias.push(lat);
                let perda = (passo.rede.perda_base_pct() + rng.ruido(0.4)).max(0.0);
                (Some(lat), perda)
            }
            None => (None, 100.0),
        };

        // Sensores: gravidade aponta conforme a orientação + ruído da semente.
        let (gx, gy) = match passo.orientacao {
            Orientacao::Retrato => (0.0, -9.81),
            Orientacao::Paisagem => (-9.81, 0.0),
        };
        let acelerometro = [
            gx + rng.ruido(0.25),
            gy + rng.ruido(0.25),
            rng.ruido(0.25),
        ];
        let giroscopio = [rng.ruido(0.05), rng.ruido(0.05), rng.ruido(0.05)];
        // GPS anda devagarinho (passeio determinístico) e perde precisão offline.
        latitude += rng.ruido(0.000_04);
        longitude += rng.ruido(0.000_04);
        let precisao_gps_m = match passo.rede {
            Rede::Offline => 48.0 + rng.fracao() * 30.0,
            _ => 4.0 + rng.fracao() * 6.0,
        };

        // CPU oscila em volta da carga pedida; memória acompanha a carga.
        let cpu_pct = (passo.carga_cpu_pct as f64 + rng.ruido(6.0)).clamp(0.0, 100.0);
        let base_memoria = dispositivo.ram_mb as f64 * 0.32;
        let memoria_usada_mb = (base_memoria
            + dispositivo.ram_mb as f64 * 0.45 * (passo.carga_cpu_pct as f64 / 100.0)
            + rng.ruido(90.0))
        .clamp(0.0, dispositivo.ram_mb as f64) as u32;

        let (largura_px, altura_px) = match passo.orientacao {
            Orientacao::Retrato => (dispositivo.largura_px, dispositivo.altura_px),
            Orientacao::Paisagem => (dispositivo.altura_px, dispositivo.largura_px),
        };

        linha.push(Registro {
            passo: i + 1,
            rotulo: passo.rotulo.clone(),
            tempo_s,
            bateria_pct: restante_mah / capacidade * 100.0,
            bateria_mah_restante: restante_mah,
            corrente_ma: corrente,
            rede: passo.rede,
            latencia_ms,
            perda_pct,
            orientacao: passo.orientacao,
            largura_px,
            altura_px,
            brilho_pct: passo.brilho_pct,
            cpu_pct,
            memoria_usada_mb,
            sensores: Sensores {
                acelerometro,
                giroscopio,
                latitude,
                longitude,
                precisao_gps_m,
            },
        });
        anterior = Some(passo);
    }

    let bateria_final_pct = restante_mah / capacidade * 100.0;
    Ok(Resultado {
        resumo: Resumo {
            duracao_total_s: tempo_s,
            bateria_inicial_pct: cenario.bateria_inicial_pct,
            bateria_final_pct,
            consumo_mah: capacidade * (cenario.bateria_inicial_pct - bateria_final_pct) / 100.0,
            latencia_media_ms: if latencias.is_empty() {
                None
            } else {
                Some(latencias.iter().sum::<f64>() / latencias.len() as f64)
            },
            giros,
            trocas_de_rede: trocas,
            desligou,
        },
        dispositivo,
        semente: cenario.semente,
        linha_do_tempo: linha,
    })
}

// ---------------------------------------------------------------- cenário JSON

pub fn cenario_de_json(texto: &str) -> Result<Cenario, String> {
    let raiz = json::analisar(texto)?;
    let dispositivo_id = raiz
        .get("dispositivo")
        .and_then(Valor::texto)
        .unwrap_or("aurora-x1")
        .to_string();
    let semente = raiz
        .get("semente")
        .and_then(Valor::numero)
        .map(|n| n as u64)
        .unwrap_or(42);
    let bateria_inicial_pct = raiz
        .get("bateria_inicial_pct")
        .and_then(Valor::numero)
        .unwrap_or(100.0);
    let passos_json = raiz
        .get("passos")
        .and_then(Valor::lista)
        .ok_or("cenário precisa de uma lista \"passos\"")?;
    let mut passos = Vec::new();
    for (i, p) in passos_json.iter().enumerate() {
        let padrao = Passo::default();
        let rede = match p.get("rede").and_then(Valor::texto) {
            Some(s) => Rede::de_texto(s).map_err(|e| format!("passo {}: {e}", i + 1))?,
            None => padrao.rede,
        };
        let orientacao = match p.get("orientacao").and_then(Valor::texto) {
            Some(s) => Orientacao::de_texto(s).map_err(|e| format!("passo {}: {e}", i + 1))?,
            None => padrao.orientacao,
        };
        passos.push(Passo {
            rotulo: p
                .get("rotulo")
                .and_then(Valor::texto)
                .unwrap_or("passo")
                .to_string(),
            segundos: p
                .get("segundos")
                .and_then(Valor::numero)
                .map(|n| n.max(0.0) as u64)
                .unwrap_or(padrao.segundos),
            rede,
            orientacao,
            brilho_pct: p
                .get("brilho_pct")
                .and_then(Valor::numero)
                .map(|n| n.clamp(0.0, 100.0) as u32)
                .unwrap_or(padrao.brilho_pct),
            carga_cpu_pct: p
                .get("carga_cpu_pct")
                .and_then(Valor::numero)
                .map(|n| n.clamp(0.0, 100.0) as u32)
                .unwrap_or(padrao.carga_cpu_pct),
        });
    }
    Ok(Cenario {
        dispositivo_id,
        semente,
        bateria_inicial_pct,
        passos,
    })
}

pub const CENARIO_EXEMPLO_JSON: &str = r#"{
  "dispositivo": "aurora-x1",
  "semente": 739,
  "bateria_inicial_pct": 92,
  "passos": [
    {"rotulo": "abrir o app no Wi-Fi", "segundos": 120, "rede": "wifi", "orientacao": "retrato", "brilho_pct": 55, "carga_cpu_pct": 30},
    {"rotulo": "vídeo em paisagem", "segundos": 300, "rede": "wifi", "orientacao": "paisagem", "brilho_pct": 80, "carga_cpu_pct": 55},
    {"rotulo": "sair de casa no 4G", "segundos": 240, "rede": "4g", "orientacao": "retrato", "brilho_pct": 90, "carga_cpu_pct": 45},
    {"rotulo": "metrô sem sinal", "segundos": 180, "rede": "offline", "orientacao": "retrato", "brilho_pct": 40, "carga_cpu_pct": 15},
    {"rotulo": "jogo pesado no 4G", "segundos": 420, "rede": "4g", "orientacao": "paisagem", "brilho_pct": 100, "carga_cpu_pct": 92}
  ]
}
"#;

pub fn cenario_demo() -> Cenario {
    cenario_de_json(CENARIO_EXEMPLO_JSON).expect("cenário de exemplo é válido")
}

pub fn demo() -> Resultado {
    simular(&cenario_demo()).expect("demo é válida")
}

#[cfg(test)]
mod testes {
    use super::*;

    fn passo(segundos: u64, rede: Rede, brilho: u32, cpu: u32) -> Passo {
        Passo {
            segundos,
            rede,
            brilho_pct: brilho,
            carga_cpu_pct: cpu,
            ..Passo::default()
        }
    }

    #[test]
    fn catalogo_tem_celulares_e_tablets() {
        let c = catalogo();
        assert_eq!(c.len(), 4);
        assert!(c.iter().any(|d| d.tipo == Tipo::Celular));
        assert!(c.iter().any(|d| d.tipo == Tipo::Tablet));
        assert!(buscar_dispositivo("aurora-x1").is_some());
        assert!(buscar_dispositivo("inexistente").is_none());
    }

    #[test]
    fn bateria_drena_mais_com_brilho_e_4g() {
        let d = buscar_dispositivo("aurora-x1").unwrap();
        let leve = corrente_ma(&d, &passo(60, Rede::Wifi, 30, 10));
        let pesado = corrente_ma(&d, &passo(60, Rede::QuatroG, 100, 90));
        assert!(pesado > leve * 2.0, "{pesado} vs {leve}");
    }

    #[test]
    fn tablet_gasta_mais_tela_que_celular() {
        let celular = buscar_dispositivo("aurora-x1").unwrap();
        let tablet = buscar_dispositivo("laje-10").unwrap();
        let p = passo(60, Rede::Wifi, 70, 30);
        assert!(corrente_ma(&tablet, &p) > corrente_ma(&celular, &p));
    }

    #[test]
    fn mesma_semente_mesma_linha_do_tempo() {
        let a = demo();
        let b = demo();
        assert_eq!(a, b);
        assert_eq!(a.para_json(), b.para_json());
    }

    #[test]
    fn semente_diferente_muda_sensores() {
        let mut c = cenario_demo();
        let a = simular(&c).unwrap();
        c.semente = 1;
        let b = simular(&c).unwrap();
        assert_ne!(
            a.linha_do_tempo[0].sensores.acelerometro,
            b.linha_do_tempo[0].sensores.acelerometro
        );
        // Mas a drenagem (determinística, sem ruído) é a mesma.
        assert_eq!(a.resumo.bateria_final_pct, b.resumo.bateria_final_pct);
    }

    #[test]
    fn paisagem_troca_dimensoes_e_gravidade() {
        let r = demo();
        let retrato = &r.linha_do_tempo[0];
        let paisagem = &r.linha_do_tempo[1];
        assert_eq!((retrato.largura_px, retrato.altura_px), (1080, 2400));
        assert_eq!((paisagem.largura_px, paisagem.altura_px), (2400, 1080));
        assert!(retrato.sensores.acelerometro[1] < -9.0);
        assert!(paisagem.sensores.acelerometro[0] < -9.0);
        assert_eq!(r.resumo.giros, 3);
    }

    #[test]
    fn offline_nao_tem_latencia_e_perde_tudo() {
        let r = demo();
        let metro = &r.linha_do_tempo[3];
        assert_eq!(metro.rede, Rede::Offline);
        assert_eq!(metro.latencia_ms, None);
        assert_eq!(metro.perda_pct, 100.0);
        assert!(metro.sensores.precisao_gps_m > 40.0);
        assert_eq!(r.resumo.trocas_de_rede, 3);
    }

    #[test]
    fn bateria_nunca_fica_negativa_e_marca_desligamento() {
        let cenario = Cenario {
            dispositivo_id: "brisa-mini".to_string(),
            semente: 7,
            bateria_inicial_pct: 3.0,
            passos: vec![passo(7200, Rede::QuatroG, 100, 100)],
        };
        let r = simular(&cenario).unwrap();
        assert_eq!(r.resumo.bateria_final_pct, 0.0);
        assert!(r.resumo.desligou);
    }

    #[test]
    fn cenario_invalido_da_erro_claro() {
        assert!(cenario_de_json("{}").is_err());
        assert!(cenario_de_json("não é json").is_err());
        let mut c = cenario_demo();
        c.dispositivo_id = "nope".to_string();
        assert!(simular(&c).unwrap_err().contains("catálogo"));
        let mut c = cenario_demo();
        c.passos.clear();
        assert!(simular(&c).is_err());
    }

    #[test]
    fn memoria_fica_dentro_da_ram() {
        let r = demo();
        for registro in &r.linha_do_tempo {
            assert!(registro.memoria_usada_mb <= r.dispositivo.ram_mb);
            assert!(registro.cpu_pct >= 0.0 && registro.cpu_pct <= 100.0);
        }
    }
}
