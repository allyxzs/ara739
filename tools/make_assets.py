#!/usr/bin/env python3
"""Desenha assets/print.png e assets/demo.gif do ARA 739 com PIL:
o gabinete de fliperama (marquee luminoso, tela CRT com o aparelho
virtual, joystick, botões coloridos e moedeiro). Sem rede, sem fontes
baixadas — usa DejaVu do sistema se houver, senão a fonte padrão do PIL.
"""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

RAIZ = Path(__file__).resolve().parent.parent
ASSETS = RAIZ / "assets"

FUNDO = (25, 20, 16)
GABINETE = (124, 36, 36)
GABINETE_ESCURO = (61, 14, 14)
MARQUEE = (255, 210, 63)
MARQUEE_TEXTO = (124, 20, 20)
CRT = (11, 31, 22)
VERDE = (157, 255, 196)
VERDE_ESCURO = (95, 214, 143)
AMARELO = (255, 210, 63)


def fonte(tamanho, mono=False, negrito=False):
    candidatos = []
    if mono:
        candidatos = [
            "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf" if negrito
            else "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"
        ]
    else:
        candidatos = [
            "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if negrito
            else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
        ]
    for caminho in candidatos:
        try:
            return ImageFont.truetype(caminho, tamanho)
        except OSError:
            continue
    return ImageFont.load_default()


def texto_centrado(d, caixa, texto, fnt, cor):
    x0, y0, x1, y1 = caixa
    caixa_texto = d.textbbox((0, 0), texto, font=fnt)
    largura = caixa_texto[2] - caixa_texto[0]
    altura = caixa_texto[3] - caixa_texto[1]
    d.text((x0 + (x1 - x0 - largura) / 2 - caixa_texto[0],
            y0 + (y1 - y0 - altura) / 2 - caixa_texto[1]), texto, font=fnt, fill=cor)


def desenhar(bateria_pct=91.1, tempo_s=420, fase=0, paisagem=False, rede="wifi"):
    """Um quadro do gabinete. fase alterna as lâmpadas do marquee."""
    img = Image.new("RGB", (1000, 780), FUNDO)
    d = ImageDraw.Draw(img)
    # sombra e corpo do gabinete
    d.rounded_rectangle([150, 30, 850, 760], 30, fill=(0, 0, 0))
    d.rounded_rectangle([140, 20, 840, 750], 30, fill=GABINETE, outline=GABINETE_ESCURO, width=6)
    d.rectangle([140, 120, 840, 750], fill=GABINETE)
    # marquee luminoso
    d.rounded_rectangle([140, 20, 840, 128], 30, fill=MARQUEE)
    d.rectangle([140, 90, 840, 128], fill=MARQUEE)
    for i in range(12):
        x = 175 + i * 59
        acesa = (i + fase) % 2 == 0
        cor = (255, 247, 214) if acesa else (201, 138, 27)
        if acesa:
            d.ellipse([x - 13, 27, x + 13, 53], fill=(255, 223, 107))
        d.ellipse([x - 8, 32, x + 8, 48], fill=cor)
    texto_centrado(d, (140, 52, 840, 104), "ARA 739", fonte(46, negrito=True), MARQUEE_TEXTO)
    texto_centrado(d, (140, 100, 840, 126), "EMULADOR DE DISPOSITIVOS · TESTE SEM HARDWARE",
                   fonte(15, negrito=True), (93, 58, 8))
    # moldura e tela CRT
    d.rounded_rectangle([180, 152, 800, 520], 36, fill=(23, 18, 14))
    d.rounded_rectangle([200, 170, 780, 502], 28, fill=CRT)
    for y in range(176, 500, 5):  # scanlines
        d.line([206, y, 774, y], fill=(7, 22, 15))
    mono = fonte(16, mono=True)
    mono_pequena = fonte(14, mono=True)
    d.text((222, 186), "CRÉDITOS 3", font=mono, fill=VERDE_ESCURO)
    d.text((640, 186), f"TEMPO {tempo_s}s", font=mono, fill=VERDE_ESCURO)
    # aparelho virtual dentro da CRT
    if paisagem:
        caixa = (228, 280, 468, 404)
        dimensao = "2400×1080 · paisagem"
    else:
        caixa = (252, 222, 372, 456)
        dimensao = "1080×2400 · retrato"
    d.rounded_rectangle(caixa, 16, fill=(16, 41, 27), outline=VERDE, width=3)
    texto_centrado(d, (caixa[0], caixa[1] + 14, caixa[2], caixa[1] + 44),
                   "Aurora X1", fonte(19, mono=True, negrito=True), VERDE)
    texto_centrado(d, (caixa[0], caixa[1] + 44, caixa[2], caixa[1] + 68),
                   dimensao, mono_pequena, VERDE_ESCURO)
    # barra de bateria do aparelho
    bx0, bx1 = caixa[0] + 18, caixa[2] - 18
    by = caixa[3] - 58
    d.rounded_rectangle([bx0, by, bx1, by + 20], 5, outline=VERDE, width=2)
    cor_bateria = (255, 90, 78) if bateria_pct < 20 else (87, 227, 137)
    d.rectangle([bx0 + 3, by + 3, bx0 + 3 + (bx1 - bx0 - 6) * bateria_pct / 100, by + 17],
                fill=cor_bateria)
    texto_centrado(d, (caixa[0], by + 24, caixa[2], by + 48),
                   f"{bateria_pct:.1f}%", mono, VERDE)
    # medidores à direita
    latencia = {"wifi": "17 ms", "4g": "91 ms", "offline": "sem resposta"}[rede]
    linhas = [
        ("REDE", f"{rede} · {latencia}"),
        ("BRILHO", "80% · CARGA CPU 55%"),
        ("CPU", "53% · MEMÓRIA 4680 MB"),
        ("ACELERÔMETRO", "-9.79, 0.12, -0.05" if paisagem else "0.11, -9.83, 0.04"),
        ("GPS", "-23.55052, -46.63331"),
        ("CORRENTE", "498 mA"),
    ]
    y = 238
    for rotulo, valor in linhas:
        d.text((500, y), rotulo, font=mono_pequena, fill=VERDE_ESCURO)
        d.text((500, y + 20), valor, font=mono, fill=(234, 255, 241))
        y += 46
    # painel de controle
    d.rounded_rectangle([180, 544, 800, 724], 18, fill=(42, 30, 19), outline=(23, 16, 8), width=4)
    # joystick
    d.ellipse([238, 668, 338, 694], fill=(23, 16, 8))
    d.rectangle([281, 606, 295, 676], fill=(190, 190, 190))
    d.ellipse([258, 562, 318, 622], fill=(217, 43, 31), outline=(124, 15, 8), width=3)
    d.ellipse([272, 574, 292, 594], fill=(255, 154, 138))
    texto_centrado(d, (228, 694, 348, 718), "JOYSTICK", fonte(12, negrito=True), (201, 184, 163))
    # botões coloridos
    botoes = [((430, 612), (31, 111, 217), "GIRAR"),
              ((528, 612), (224, 69, 123), "REDE"),
              ((626, 612), (31, 174, 84), "+60s")]
    for (cx, cy), cor, rotulo in botoes:
        d.ellipse([cx - 36, cy - 30, cx + 36, cy + 42], fill=(0, 0, 0))
        d.ellipse([cx - 36, cy - 38, cx + 36, cy + 34], fill=cor, outline=(0, 0, 0), width=3)
        d.ellipse([cx - 20, cy - 30, cx + 2, cy - 12], fill=tuple(min(255, c + 70) for c in cor))
        texto_centrado(d, (cx - 50, cy + 44, cx + 50, cy + 68), rotulo,
                       fonte(13, negrito=True), (201, 184, 163))
    # moedeiro / coin slot
    d.rounded_rectangle([700, 566, 788, 716], 10, fill=(170, 176, 182), outline=(76, 82, 87), width=3)
    texto_centrado(d, (700, 574, 788, 600), "25¢", fonte(18, negrito=True), (34, 38, 42))
    d.rounded_rectangle([738, 606, 750, 656], 4, fill=(20, 22, 26))
    texto_centrado(d, (700, 662, 788, 688), "FICHAS: 3", fonte(14, mono=True, negrito=True), (34, 38, 42))
    d.rounded_rectangle([716, 688, 772, 710], 6, fill=MARQUEE_TEXTO)
    texto_centrado(d, (716, 688, 772, 710), "FICHA", fonte(12, negrito=True), (255, 233, 168))
    return img


def main():
    ASSETS.mkdir(exist_ok=True)
    print_img = desenhar(bateria_pct=91.1, tempo_s=420, fase=0, paisagem=True, rede="wifi")
    print_img.save(ASSETS / "print.png")

    # GIF curto: a bateria drena, o tempo anda, as lâmpadas piscam e o
    # aparelho gira no meio — como na página.
    quadros = []
    etapas = [
        (92.0, 0, False, "wifi"), (91.8, 120, False, "wifi"),
        (91.1, 420, True, "wifi"), (90.4, 660, False, "4g"),
        (90.2, 840, False, "offline"), (88.6, 1260, True, "4g"),
    ]
    for i, (bateria, tempo, paisagem, rede) in enumerate(etapas):
        quadros.append(desenhar(bateria, tempo, fase=i, paisagem=paisagem, rede=rede)
                       .resize((700, 546)))
    quadros[0].save(ASSETS / "demo.gif", save_all=True, append_images=quadros[1:],
                    duration=650, loop=0)
    print("assets/print.png e assets/demo.gif gerados")


if __name__ == "__main__":
    main()
