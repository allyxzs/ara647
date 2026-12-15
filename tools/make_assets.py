#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) com PIL.

Cena: agenda telefônica de couro marrom com argolas douradas, página
pautada creme e abas alfabéticas na lateral; a animação passeia o
destaque pelas abas A-E e revela o contato da letra. Dados reais da
demo (8 entradas, 5 contatos, 3 duplicados fundidos, 1 conflito).
"""
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(__file__), "..")
L, A = 820, 460


def fonte(tamanho, negrito=False, serifada=False):
    if serifada:
        nomes = ["DejaVuSerif-Bold.ttf" if negrito else "DejaVuSerif.ttf"]
    else:
        nomes = ["DejaVuSans-Bold.ttf" if negrito else "DejaVuSans.ttf"]
    for nome in nomes:
        caminho = "/usr/share/fonts/truetype/dejavu/" + nome
        if os.path.exists(caminho):
            return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


CONTATOS = [
    ("A", "Ana Souza", "+5511987654321 · ana@exemplo.com", "celular gmail trabalho"),
    ("B", "Bruno Lima", "+5521976543210 · bruno@exemplo.com", "celular gmail"),
    ("C", "Carla Mendes", "+553134567890 · carla@exemplo.com", "celular"),
    ("D", "Diego Prado", "diego@exemplo.com", "gmail"),
    ("E", "Elisa Rocha", "+5541998761234 · elisa@exemplo.com", "trabalho"),
]


def cena(t):
    """t em 0..1: aba destacada passeia de A até E."""
    img = Image.new("RGB", (L, A), (74, 50, 32))
    dr = ImageDraw.Draw(img)
    for x in range(-A, L, 28):  # textura do couro em diagonais
        dr.line([(x, 0), (x + A, A)], fill=(82, 56, 38), width=10)
    dr.text((30, 18), "ARA 647 — Sincronizador de Contatos",
            font=fonte(26, True, True), fill=(240, 223, 188))
    dr.text((30, 52), "8 entradas de 3 fontes → 5 contatos · 3 duplicados fundidos · 1 conflito",
            font=fonte(15), fill=(216, 196, 154))
    # capa de couro + lombada + argolas
    dr.rounded_rectangle([70, 92, 726, 432], 16, fill=(107, 68, 38),
                         outline=(60, 38, 20), width=4)
    dr.rounded_rectangle([70, 92, 104, 432], 14, fill=(84, 52, 28))
    for y in (132, 212, 292, 372):
        dr.ellipse([92, y - 14, 120, y + 14], outline=(201, 164, 92), width=5)
    # página pautada
    dr.rounded_rectangle([126, 108, 664, 416], 6, fill=(247, 238, 211))
    for y in range(140, 416, 34):
        dr.line([(140, y), (650, y)], fill=(231, 217, 180), width=2)
    ativa = min(4, int(t * 5))
    # abas alfabéticas
    for i, (letra, *_resto) in enumerate(CONTATOS):
        y = 116 + i * 58
        cor = (181, 83, 60) if i == ativa else (233, 217, 174)
        texto = (255, 248, 230) if i == ativa else (93, 59, 34)
        dr.rounded_rectangle([664, y, 718, y + 44], 8, fill=cor,
                             outline=(138, 95, 54), width=3)
        dr.text((691, y + 8), letra, font=fonte(22, True, True), fill=texto, anchor="ma")
    # contatos da página; o da aba ativa ganha destaque
    for i, (_letra, nome, detalhe, fontes) in enumerate(CONTATOS):
        y = 122 + i * 56
        if i == ativa:
            dr.rounded_rectangle([136, y - 4, 654, y + 44], 6, fill=(240, 223, 188))
        dr.text((148, y), nome, font=fonte(19, True, True), fill=(58, 42, 26))
        dr.text((148, y + 24), detalhe, font=fonte(13), fill=(106, 81, 54))
        dr.text((646, y + 4), fontes, font=fonte(12), fill=(122, 74, 43), anchor="ra")
    dr.text((30, 436), "127.0.0.1:6470 · nada sai da máquina",
            font=fonte(13), fill=(216, 196, 154))
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena(0.1).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(i / 11) for i in range(12)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=180, loop=0)
    print("print.png e demo.gif gerados (820x460, 12 quadros)")


if __name__ == "__main__":
    main()
