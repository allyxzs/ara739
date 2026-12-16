<p align="center">
  <img src="assets/demo.gif" alt="ARA 739 em ação: a bateria do aparelho virtual drena na tela do fliperama enquanto o tempo anda" width="700">
</p>

<p align="center">
  <img src="assets/logo.svg" alt="Logo do ARA 739: gabinete de fliperama com celular virtual na tela" width="160">
</p>

# ARA 739 · Emulador de Dispositivos

**Celulares e tablets virtuais para testar sem hardware — insira a ficha, aperte o botão verde e veja a bateria drenar.**

O ARA 739 simula aparelhos móveis completos na sua máquina: perfil do
dispositivo (tela, densidade, sistema, RAM, bateria em mAh, núcleos) e uma
simulação determinística por passos de tempo. A bateria drena conforme
brilho da tela, rede e carga de CPU; os sensores (acelerômetro, giroscópio e
GPS) respondem com valores pseudoaleatórios de semente fixa; a rede alterna
entre Wi-Fi, 4G e offline com latência e perda de pacotes; girar o aparelho
troca as dimensões da tela e a direção da gravidade no acelerômetro.

Tudo é **local e privado**: zero crates externas (só a biblioteca padrão do
Rust), servidor apenas em `127.0.0.1:7390`, nenhum dado sai da sua máquina.

## O gabinete

A interface é um **fliperama**: marquee luminoso com lâmpadas piscando, tela
CRT com scanlines mostrando o aparelho virtual e os medidores, painel de
controle com joystick (sobe brilho e carga) e botões físicos coloridos —
azul gira a orientação, rosa troca a rede, verde roda +60 segundos de
simulação — e um moedeiro: cada passo custa uma ficha.

<p align="center">
  <img src="assets/print.png" alt="Print do gabinete arcade do ARA 739" width="760">
</p>

## O que ele faz

- **Catálogo de aparelhos virtuais**: Aurora X1 e Brisa Mini (celulares),
  Laje 10 e Quadro 8 (tablets), cada um com tela, dpi, sistema, RAM,
  bateria e núcleos próprios.
- **Bateria que drena de verdade**: corrente modelada em mA (tela pelo
  brilho e pelo tamanho, rádio por tipo de rede, CPU pela carga e pelos
  núcleos) convertida em mAh consumidos — tablet aceso gasta mais, 4G gasta
  mais que Wi-Fi, e se zerar o aparelho desliga no meio do cenário.
- **Sensores com semente**: acelerômetro com a gravidade apontando conforme
  a orientação, giroscópio e GPS que passeia devagarinho e perde precisão
  offline. Mesma semente, mesmos valores — sempre.
- **Rede simulada**: Wi-Fi (~18 ms), 4G (~86 ms) e offline (sem resposta,
  100% de perda), com jitter determinístico.
- **Cenários reproduzíveis em JSON**: descreva os passos (tempo, rede,
  orientação, brilho, carga) e receba a linha do tempo completa + resumo
  final, idênticos a cada execução com a mesma semente. Perfeito para
  comparar "e se o usuário ficar 10 minutos no 4G com brilho máximo?".

## Exemplo conferido

Saída real de `./bin/ara739 demo` (o mesmo cenário de `exemplo/cenario.json`):

```text
ARA 739 · Emulador de Dispositivos — Aurora X1 (celular, 1080×2400 @ 420 dpi, 8192 MB RAM, 5000 mAh)
Semente 739 · referência 2026-12-16

tempo  passo                         bateria  rede     latência  tela        CPU   memória
 120s  abrir o app no Wi-Fi           91.8%  wifi         21 ms  1080×2400    32%   3697 MB
 420s  vídeo em paisagem              91.1%  wifi         22 ms  2400×1080    52%   4727 MB
 660s  sair de casa no 4G             90.4%  4g           68 ms  1080×2400    43%   4369 MB
 840s  metrô sem sinal                90.2%  offline       —     1080×2400    16%   3170 MB
1260s  jogo pesado no 4G              88.6%  4g          106 ms  2400×1080    91%   6102 MB

Resumo: 1260s simulados · bateria 92.0% → 88.6% (consumo de 169 mAh) · latência média 54 ms · 3 giro(s) · 3 troca(s) de rede
```

## Gráfico

Gerado pelo próprio código (`./bin/ara739 grafico`), byte a byte igual a
cada execução — o `make check` confere com `diff`:

<p align="center">
  <img src="assets/grafico.svg" alt="Gráfico da bateria e da latência ao longo do cenário de demonstração" width="880">
</p>

## Como rodar

Requer Rust (cargo) — nenhuma crate é baixada.

```sh
make demo        # cenário de demonstração determinístico
make simular     # simula exemplo/cenario.json
make dispositivos
make serve       # gabinete arcade em http://127.0.0.1:7390
make test        # testes unitários + integração
make check       # testes + gráfico conferido byte a byte + CLI no exemplo
```

Ou direto pelo lançador:

```sh
./bin/ara739 demo
./bin/ara739 simular exemplo/cenario.json
./bin/ara739 dispositivos
./bin/ara739 grafico assets/grafico.svg
./bin/ara739 serve
./bin/ara739 --version
./bin/ara739 --help
```

### Formato do cenário

```json
{
  "dispositivo": "aurora-x1",
  "semente": 739,
  "bateria_inicial_pct": 92,
  "passos": [
    {"rotulo": "vídeo em paisagem", "segundos": 300, "rede": "wifi",
     "orientacao": "paisagem", "brilho_pct": 80, "carga_cpu_pct": 55}
  ]
}
```

Redes: `wifi`, `4g`, `offline`. Orientações: `retrato`, `paisagem`.
Aparelhos: `aurora-x1`, `brisa-mini`, `laje-10`, `quadro-8`.

## API JSON

Com `serve` no ar (só em `127.0.0.1:7390`):

| Rota | O que devolve |
| --- | --- |
| `GET /` | a página do gabinete arcade |
| `GET /api/health` | `{"ok":true,"agente":"ara739","porta":7390,"versao":"1.0.0"}` |
| `GET /api/dispositivos` | catálogo de aparelhos virtuais |
| `GET /api/demo` | linha do tempo + resumo do cenário de demonstração |
| `POST /api/simular` | simula o cenário JSON do corpo (vazio = cenário de exemplo) |

## Testes

`cargo test` cobre o núcleo (drenagem de bateria por brilho/rede/tamanho de
tela, sensores e reprodutibilidade por semente, offline sem latência, giro
trocando dimensões e gravidade, bateria que nunca fica negativa, memória
dentro da RAM), a demo e o gráfico determinísticos, o exemplo do repositório
batendo com a demo, e o servidor (handler puro + servidor real em porta
efêmera: health, demo, POST e página).

## Privacidade

Local e privado por construção: sem rede externa, sem CDN, sem telemetria,
sem crates. O servidor escuta só em `127.0.0.1:7390` e os cenários são
arquivos seus, lidos do disco apenas quando você pede.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
