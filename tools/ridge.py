"""岩脊巨像：四行依次为呼吸、举拳蓄力、砸地收招和受创。坐标为 64px 原生像素。"""
from pathlib import Path
from PIL import Image, ImageDraw

INK = '#161a32'
GOLD = '#ffbc44'
LIGHT = '#fff4bd'
STONE = ('#30334d', '#4b536e', '#747f99', '#a1b3c7')
BRASS = ('#733932', '#ab6030', '#eb9f3e', '#ffe187')
JADE = ('#143e5c', '#137e96', '#35daca', '#cbffef')


def frame(row, i):
    im = Image.new('RGBA', (64, 64))
    pen = ImageDraw.Draw(im)
    # 手臂和身体分轨，预备时先下沉再举臂，攻击时拳先落地。
    dy = [[0, -1, -2, -2, -1, 0], [2, 1, 0, -1, -2, -3],
          [4, 5, 4, 2, 1, 0], [-3, -2, 1, 2, 1, 0]][row][i]
    hand = [[41, 40, 39, 40, 41, 42], [44, 39, 32, 25, 19, 15],
            [49, 50, 49, 47, 44, 41], [34, 36, 44, 46, 43, 41]][row][i]
    x = 32 + ([3, -2, 1, -1, 0, 0][i] if row == 3 else 0)
    y = 32 + dy
    glow = LIGHT if row == 1 and i >= 3 else '#70fff1'

    def poly(c, *pts):
        pen.polygon(pts, fill=c)

    def rock(cx, cy, w, h, colors=STONE):
        a, b, c, d = colors
        l, r, u, v = cx-w, cx+w, cy-h, cy+h
        poly(INK, (l, cy-2), (cx-w//2, u), (r-3, u+1), (r, cy),
             (r-2, v-2), (cx, v), (l+2, v-1))
        poly(a, (l+1, cy-1), (cx, u+1), (r-1, cy), (r-3, v-3), (cx, v-1), (l+3, v-2))
        poly(b, (l+1, cy-1), (cx-w//2, u+1), (r-4, u+2), (r-2, cy+1), (cx, v-3), (l+2, cy+2))
        poly(c, (l+1, cy-2), (cx-w//2, u+1), (r-4, u+2), (cx+1, cy), (l+3, cy+2))
        pen.line([(l+2, cy-2), (cx-w//2, u+1), (r-4, u+2)], d)

    for s in (-1, 1):
        rock(32+s*9, 47, 8, 9)
        rock(32+s*10, 53, 9, 5)
        rock(x+s*17, y, 10, 10)
        # 两侧风蚀尖塔，嵌入绿松石矿脉。
        z = x+s*14
        poly(INK, (z-6, y-5), (z+s*3, y-24), (z+6, y-5))
        poly(BRASS[2], (z-4, y-6), (z+s*3, y-21), (z+4, y-6))
        pen.line([(z+s*2, y-16), (z, y-7)], glow, 2)
    rock(x, y+5, 17, 14)
    rock(x, y+9, 10, 9, BRASS)
    rock(x, y+8, 6, 7, JADE)
    pen.line([(x, y+4), (x+2, y+8), (x, y+11), (x-2, y+8), (x, y+4)], glow)
    for s in (-1, 1):
        rock(x+s*14, y-4, 10, 8)
        pen.line([(x+s*20, y-6), (x+s*11, y+2), (x+s*6, y+2)], GOLD, 2)
    # 石面具、眉脊与日轮冠。
    rock(x, y-8, 12, 11)
    poly(INK, (x-10, y-10), (x, y-7), (x+10, y-10), (x+5, y-3), (x, y), (x-5, y-3))
    for s in (-1, 1):
        pen.line([(x+s*7, y-8), (x+s*3, y-6)], glow, 2)
        pen.line([(x+s*8, y-13), (x+s*4, y-12), (x, y-9)], GOLD)
    rock(x, y-17, 6, 7, BRASS)
    pen.line([(x, y-21), (x, y-15)], LIGHT, 2)
    for s in (-1, 1):
        z = 32+s*(21 if row == 1 else 20)
        pen.line([(x+s*17, y-1), (z, hand)], INK, 12)
        rock(z, (hand+y)//2, 7, 7, BRASS)
        rock(z, hand, 9, 10)
        for j in (-1, 0, 1):
            a = z+j*4
            pen.rectangle((a-2, hand, a+1, hand+5), STONE[1], INK)
            pen.line([(a-1, hand+1), (a, hand+1)], STONE[3])
        pen.line([(z-5, hand-5), (z, hand-3), (z+5, hand-5)], glow if row == 1 else GOLD, 2)
    return im


if __name__ == '__main__':
    sheet = Image.new('RGBA', (384, 256))
    for row in range(4):
        for i in range(6):
            sheet.paste(frame(row, i), (64*i, 64*row))
    sheet.save(Path(__file__).resolve().parents[1] / 'assets/ridge.png')
