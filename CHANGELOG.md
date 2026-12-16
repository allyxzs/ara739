# Changelog

## 1.0.0 — 2026-12-16

- Lançamento do ARA 739 · Emulador de Dispositivos.
- Catálogo com 4 aparelhos virtuais (2 celulares, 2 tablets): tela,
  densidade, sistema, RAM, bateria e núcleos.
- Simulação determinística por passos: bateria drenando conforme
  tela/rede/CPU, sensores com semente fixa (acelerômetro, giroscópio, GPS),
  rede Wi-Fi/4G/offline com latência e perda, orientação que troca as
  dimensões e memória em uso.
- Cenários reproduzíveis em JSON (`exemplo/cenario.json`): mesma semente,
  mesma linha do tempo.
- CLI `demo`, `simular`, `dispositivos`, `grafico`, `serve`, `--version`.
- Página em gabinete de fliperama (marquee luminoso, tela CRT, joystick,
  botões físicos e moedeiro) servida só em 127.0.0.1:7390, sem rede externa.
- Zero crates externas: só a biblioteca padrão do Rust.
