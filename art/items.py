"""Tide Isle 0.3 | inventory & mining sprites. Run with Python/Pillow from any directory.
No external artwork: the handful of reused sprites are from our own 0.2 sheets.
"""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter, ImageChops

ROOT = Path(__file__).resolve().parent.parent / 'assets'
INK = '#262036'
WHITE = '#fffbea'

def ramp(s):
    return ['#' + x for x in s.split()]

# 从背光面到高光。同一矿物、矿床、金属制品共享色阶。
coal, copper, iron, tin, silver, gold, titanium, quartz, bronze, alloy, stone, bark, leaves, hide = map(ramp, [
    '151425 222038 393751 56516c 8786a2', '692c31 a9432e e57338 ffb665 ffe1ae',
    '303044 49526a 7489a2 abc9d5 e0f7f7', '264953 38767c 62a7a1 a0d8c3 e0ffda',
    '444374 6868a3 a2b4e9 d7e8ff ffffff', '90401e cb721d f4ab15 ffdb52 fff6a9',
    '4e2957 86417c c772a9 f7a9c8 ffe3f6', '193674 2159b9 258cec 54deff deffff',
    '633526 915022 be792f d79d4f f4d28b', '382260 553b9f 8663ed 45e3dc c2fff5',
    '393343 605966 948c89 bdb6a4 f6f0d3', '462336 763c35 b16135 e39448 f7c777',
    '184337 257155 50a137 94d547 ebf589', '542432 883a27 c96738 e89550 ffce82'])
ore_colors = [coal, copper, iron, tin, silver, gold, titanium, quartz]


def canvas(w=32, h=32):
    return Image.new('RGBA', (w, h))


def outline(im, color=INK):
    alpha = im.getchannel('A')
    rim = ImageChops.subtract(alpha.filter(ImageFilter.MaxFilter(3)), alpha)
    # Hollow corners on diagonal edges preserve the one-pixel stairstep.
    cross = Image.new('L', im.size)
    for x, y in ((1, 0), (-1, 0), (0, -1), (0, 1)):
        cross = ImageChops.lighter(cross, ImageChops.offset(alpha, x, y))
    base = Image.new('RGBA', im.size, color)
    base.putalpha(ImageChops.darker(cross, rim))
    return Image.alpha_composite(base, im)


def cut(sheet, i, w, size=28):
    im = sheet.crop((i*w, 0, (i+1)*w, sheet.height))
    im = im.crop(im.getbbox())
    k = size / max(im.size)
    im = im.resize(tuple(round(n*k) for n in im.size), Image.Resampling.NEAREST)
    result = canvas()
    result.alpha_composite(im, ((32-im.width)//2, (32-im.height)//2))
    return result


def spark(d, x, y, color=WHITE):
    d.line((x-2, y, x+2, y), color)
    d.line((x, y-2, x, y+2), color)


def rock(d, x, y, r, h, c, flip=1):
    def face(i, *pts):
        d.polygon([(x+round(flip*a*r/10), y+round(b*h/10)) for a,b in pts], c[i])
    face(0, (-10, -3), (-5, -10), (4, -10), (10, -5), (10, -1), (6, 0), (-8, 0))
    face(1, (-9, -3), (-4, -9), (3, -10), (9, -5), (7, -2), (4, -1), (-8, -1))
    face(2, (-9, -3), (-4, -9), (3, -10), (5, -6), (-3, -5), (-6, -1), (-8, -1))
    face(3, (-8, -4), (-4, -9), (3, -10), (0, -7), (-5, -6))
    face(3, (4, -8), (6, -7), (8, -5), (4, -4), (0, -2))
    face(4, (-5, -8), (-4, -9), (1, -10), (-2, -9))


def shard(d, x, y, r, h, tilt, c):
    top = (x+tilt, y-h)
    a = (x+tilt-r, y-h+r+1)
    b = (x+tilt+r, y-h+r)
    m = (x+tilt-1, y-h+r+2)
    d.polygon([top, b, (x+r,y-2), (x,y), (x-r,y-1), a], c[0])
    d.polygon([top, b, (x+r-1,y-3), (x,y-1), m], c[1])
    d.polygon([a, top, m, (x,y-1), (x-r+1,y-3)], c[2])
    d.polygon([top, a, m, b], c[3])
    d.line([top, a, (x-r+2,y-5)], c[4])
    d.line([m,(x,y-3)],c[3])
    d.point(m, WHITE)


def mineral(i, node=False):
    im = canvas(64,80) if node else canvas()
    d = ImageDraw.Draw(im)
    c = ore_colors[i]
    if node:
        rock(d, 31, 75, 24, 25, iron if i!=2 else stone)
        rock(d, 48, 75, 12, 18, stone, -1)
        rock(d, 14, 76, 11, 14, stone)
        for x,y in [(5,76),(22,77),(43,77),(57,73)]:
            rock(d,x,y,3,3,c)
        for x,y,r,h,t in [(22,62,7,24,-8),(36,63,8,32,1),(43,64,6,17,8),
                          (28,67,6,19,-2),(38,71,4,12,3),(19,72,4,9,-1),(51,71,3,6,-2)]:
            if i in (0,1,2,5):
                rock(d,x+t//2,y,r+1,h*2//3,c,1 if t<0 else -1)
            else:
                shard(d,x,y,r,h+(9 if i==7 else 0),t,c)
        if i>=4:
            spark(d,33,34-(9 if i==7 else 0));spark(d,47,53)
    else:
        if i in (0,1,2,5):
            rock(d,17,23,11,17,c)
            rock(d,9,26,6,8,c,-1)
            rock(d,23,26,5,10,c)
        else:
            for p in [(12,25,4,15,-6),(16,26,5,23,2),(21,27,4,14,4)]:
                shard(d,*p,c)
        if i>=4:spark(d,8,7)
    return outline(im)


def ingot(c):
    im = canvas(); d = ImageDraw.Draw(im)
    d.polygon([(2,17),(8,8),(26,8),(29,18),(23,24),(3,24)],c[0])
    d.polygon([(3,17),(23,17),(22,23),(3,23)],c[1])
    d.polygon([(4,15),(22,15),(22,21),(3,21)],c[2])
    d.polygon([(23,15),(26,10),(28,18),(23,22)],c[1])
    d.polygon([(4,14),(9,8),(26,8),(21,14)],c[3])
    d.polygon([(5,14),(11,8),(15,8),(9,14)],c[4])
    d.line((13,14,19,8),c[4],2); d.line((4,15,22,15),c[4]);d.line((22,15,22,21),c[3]);d.line((4,22,21,22),c[3])
    d.line((5,16,4,20),c[3]);d.line((7,16,6,20),c[3],2)
    d.polygon([(13,19),(16,17),(19,19),(16,21)],c[1]);d.line((15,19,17,19),c[4])
    spark(d,24,9)
    if c==alloy:
        d.line((3,22,21,22,28,17),gold[3]);d.line((8,15,8,22),c[3]);d.line((10,15,10,22),c[4])
    return outline(im)


def wood(d, x, y):
    d.polygon([(x - 4, y - 2), (x + 11, y - 10), (x + 15, y - 8), (x + 16, y - 3), (x + 1, y + 4)], bark[0])
    d.polygon([(x - 3, y - 2), (x + 11, y - 9), (x + 14, y - 8), (x + 15, y - 4), (x + 2, y + 3)], bark[1])
    d.line((x - 2, y - 2, x + 11, y - 8), bark[3], 2)
    d.line((x + 2, y - 1, x + 13, y - 6), bark[2], 2)
    d.line((x + 4, y + 1, x + 13, y - 3), bark[2])
    d.line((x + 7, y - 6, x + 10, y - 1), bark[0], 2)
    d.line((x + 7, y - 7, x + 10, y - 2), gold[3])
    d.ellipse((x - 4, y - 4, x + 4, y + 4), bark[3], bark[0])
    d.ellipse((x - 2, y - 2, x + 2, y + 2), bark[4], bark[1])
    d.point((x, y), bark[1])

def resource(i):
    im = canvas()
    d = ImageDraw.Draw(im)
    if i == 0:
        for x, y in [(6, 20), (13, 23), (10, 14)]:
            wood(d, x, y)
    elif i == 6:
        for x, y, r, h in [(17, 15, 6, 6), (24, 22, 5, 5), (9, 23, 6, 6), (16, 26, 3, 3)]:
            rock(d, x, y, r, h, stone)
    elif i == 7:
        for x, y, t in [(3, 10, 7), (10, 5, 10), (25, 5, 18), (28, 12, 21), (5, 17, 8), (17, 8, 14), (27, 19, 19), (11, 14, 12)]:
            d.polygon([(t, 27), (x, y), (x + (5 if x < t else -5), y + 4), (t + 4, 26)], leaves[0])
            d.line((x, y, t + 2, 25), leaves[2], 2)
            d.line((x, y, t, y + 6), leaves[3])
            d.point((x, y), leaves[4])
        d.line((8, 27, 24, 27), leaves[1])
    elif i == 8:
        rock(d, 16, 28, 9, 6, bark)
        d.line((16, 25, 15, 15, 21, 8), bark[0], 3)
        d.line((16, 24, 15, 15, 21, 8), bark[3])
        d.line((15, 16, 7, 11), bark[2], 2)
        for x, y, f in [(18, 12, 1), (14, 16, -1), (18, 20, 1)]:
            d.polygon([(x, y), (x + f, y - 6), (x + 9 * f, y - 9), (x + 8 * f, y - 2), (x + 4 * f, y)], leaves[1])
            d.polygon([(x, y - 3), (x + 3 * f, y - 7), (x + 9 * f, y - 9)], leaves[3])
            d.line((x, y, x + 7 * f, y - 6), leaves[4])
            d.line((x + 4 * f, y - 2, x + 7 * f, y - 4), leaves[2])
    elif i == 9:
        d.polygon([(3, 8), (8, 4), (12, 7), (19, 7), (24, 4), (28, 8), (24, 14), (24, 19), (28, 24), (22, 28), (19, 25), (12, 25), (8, 28), (3, 24), (7, 18), (7, 13)], hide[1])
        d.polygon([(4, 8), (8, 5), (12, 8), (19, 8), (24, 5), (27, 8), (22, 14), (22, 20), (25, 24), (22, 26), (18, 23), (12, 23), (8, 26), (5, 24), (9, 18), (8, 13)], hide[2])
        d.line((6, 9, 8, 7, 12, 10, 19, 10, 24, 7), hide[4])
        d.line((12, 20, 20, 12), hide[1], 2)
        d.line((15, 21, 20, 16), hide[3])
        d.line((12, 17, 16, 13), hide[3])
        d.line((18, 15, 20, 17), hide[4])
        d.line((14, 18, 16, 20), hide[4])
    elif i == 25:
        for j in range(3):
            x = j * 3 + 3
            y = 5 + j
            d.ellipse((x, y, x + 18, y + 18), outline=bark[0], width=5)
            d.ellipse((x + 1, y + 1, x + 17, y + 17), outline=bronze[3], width=3)
            d.arc((x + 1, y + 1, x + 17, y + 17), 160, 290, bronze[4], 1)
        d.line((9, 17, 20, 24, 28, 21), bark[1], 5)
        d.line((9, 16, 20, 23, 28, 20), gold[4], 2)
        for x, y in [(9, 17), (12, 19), (15, 21), (18, 23), (22, 23), (25, 22)]:
            d.line((x - 1, y + 2, x + 1, y - 1), bronze[1])
    elif i == 26:
        for j in range(5):
            x = 3 + j * 5
            d.rectangle((x, 15, x + 4, 26 - j % 2), bark[2], bark[0])
            d.line((x + 1, 16, x + 1, 24), bark[4])
            d.ellipse((x, 23, x + 4, 27), bark[3], bark[0])
            d.point((x + 2, 25), bark[1])
        d.line((3, 20, 27, 20), bark[0], 3)
        d.line((3, 20, 27, 20), gold[3])
        d.line((14, 3, 14, 19), bark[0], 3)
        d.line((14, 4, 14, 18), bark[3])
        d.polygon([(16, 3), (27, 14), (16, 14)], gold[3])
        d.polygon([(16, 3), (23, 12), (16, 12)], WHITE)
        d.line((12, 9, 4, 14, 12, 14), hide[3], 2)
    elif i in (27, 29):
        c = leaves if i == 27 else gold
        d.line((5, 5, 8, 12, 16, 18, 23, 13, 26, 5), c[0], 3)
        d.line((5, 4, 8, 11, 16, 17, 23, 12, 26, 4), c[3], 2)
        for x, y in [(7, 9), (10, 13), (13, 15), (24, 10), (21, 14), (18, 16)]:
            d.point((x, y), WHITE)
        if i == 27:
            d.polygon([(8, 25), (11, 18), (23, 15), (22, 21), (18, 26), (12, 26)], leaves[1])
            d.polygon([(10, 24), (12, 19), (23, 15)], leaves[3])
            d.line((8, 27, 21, 17), leaves[4])
            d.line((15, 22, 15, 19), leaves[4])
            d.line((16, 21, 20, 21), leaves[3])
            d.ellipse((12, 12, 17, 17), gold[3], gold[0])
            d.point((14, 13), WHITE)
        else:
            d.polygon([(16, 12), (23, 19), (16, 28), (9, 19)], gold[3], gold[0])
            shard(d, 16, 25, 4, 11, 0, quartz)
            spark(d, 14, 17)
    elif i == 28:
        d.ellipse((5, 8, 25, 27), outline=silver[1], width=5)
        d.ellipse((6, 8, 24, 26), outline=silver[3], width=3)
        d.arc((6, 9, 24, 26), 70, 160, WHITE, 2)
        d.polygon([(16, 7), (20, 4), (25, 4), (28, 10), (21, 16)], silver[0])
        d.polygon([(17, 7), (21, 4), (25, 5), (27, 10), (22, 13)], quartz[2])
        d.line((18, 7, 24, 7, 22, 12), quartz[4])
        spark(d, 23, 6)
    else:
        raise ValueError(i)
    return outline(im)

def tool(k, tier):
    im = canvas()
    d = ImageDraw.Draw(im)
    c = [stone, iron, alloy][tier]
    edge = [bark, bronze, gold][tier]
    d.line((5, 26, 23, 8), INK, 6)
    d.line((5, 26, 23, 8), edge[1], 4)
    d.line((5, 25, 23, 7), edge[3], 2)
    for t in (5, 8, 11):
        d.line((t - 1, 29 - t, t + 2, 32 - t), edge[0], 2)
    d.line((4, 25, 7, 28), edge[4], 2)
    if k == 0:
        d.polygon([(9, 6), (15, 3), (22, 7), (28, 15), (28, 22), (23, 26), (15, 16), (17, 12)], c[0])
        d.polygon([(10, 6), (15, 4), (22, 8), (27, 15), (26, 21), (22, 23), (16, 16), (18, 12)], c[2])
        d.polygon([(16, 16), (21, 15), (26, 11), (28, 16), (26, 22), (23, 25)], c[3])
        d.line((23, 24, 27, 21, 28, 16), c[4], 2)
        d.line((11, 6, 15, 5, 21, 9), c[4])
        d.line((18, 16, 22, 14, 25, 11), c[1])
        d.line((15, 9, 20, 6), edge[3], 2)
    elif k == 1:
        d.polygon([(4, 4), (12, 3), (21, 6), (26, 11), (29, 20), (28, 27), (24, 18), (19, 13), (11, 8)], c[0])
        d.polygon([(5, 4), (13, 4), (20, 6), (25, 11), (28, 20), (28, 25), (24, 16), (18, 11)], c[2])
        d.line((5, 4, 12, 4, 20, 7, 25, 12, 28, 20), c[4])
        d.line((16, 11, 20, 6), edge[3], 3)
        d.line((18, 12, 22, 7), edge[0], 2)
        d.point((19, 9), WHITE)
    else:
        d.polygon([(12, 12), (19, 5), (28, 3), (27, 13), (20, 20), (15, 18)], c[0])
        d.polygon([(13, 12), (20, 5), (28, 3), (26, 12), (20, 19), (16, 17)], c[2])
        d.polygon([(13, 12), (20, 5), (28, 3), (17, 14)], c[3])
        d.line((14, 12, 20, 6, 27, 4), c[4], 2)
        d.line((16, 15, 23, 8), c[1], 2)
        d.line((13, 14, 17, 18), edge[4], 2)
        d.polygon([(3, 23), (10, 29), (4, 29)], edge[2], edge[0])
        d.line((4, 25, 7, 28), edge[4])
    if tier == 0:
        d.line((14, 14, 18, 18), bronze[4])
        d.line((12, 16, 16, 20), bronze[3])
        d.point((22, 10), stone[0])
        d.point((21, 9), stone[4])
    elif tier == 2:
        spark(d, 24, 6)
        d.line((13, 14, 17, 18), gold[3], 2)
        d.line((12, 15, 16, 19), quartz[3])
        d.point((15, 16), WHITE)
    return outline(im)

def armor(i):
    tier, k = divmod(i, 4)
    c = [hide, iron, alloy][tier]
    trim = [bronze, silver, gold][tier]
    im = canvas()
    d = ImageDraw.Draw(im)
    if k == 0:
        d.polygon([(5, 25), (5, 13), (8, 7), (13, 5), (19, 5), (24, 7), (27, 14), (27, 25), (21, 27), (20, 18), (12, 18), (11, 27)], c[0])
        d.polygon([(6, 15), (8, 9), (12, 6), (19, 6), (24, 9), (26, 15)], c[2])
        d.polygon([(7, 13), (10, 8), (15, 6), (12, 13)], c[3])
        d.line((8, 12, 12, 8), c[4], 2)
        d.rectangle((5, 14, 26, 17), trim[1])
        d.line((6, 14, 25, 14), trim[4])
        d.line((7, 16, 24, 16), trim[3])
        d.rectangle((14, 6, 17, 21), trim[2])
        d.line((15, 6, 15, 20), trim[4])
        d.line((6, 18, 7, 24, 10, 25, 10, 20), c[2], 2)
        d.line((25, 18, 24, 24, 22, 25, 22, 20), c[1], 2)
        d.line((9, 17, 12, 19, 14, 19), INK, 2)
        d.line((22, 17, 19, 19, 17, 19), INK, 2)
        if tier > 0:
            d.polygon([(13, 5), (16, 2), (22, 3), (25, 6), (18, 5), (17, 9)], hide[2] if tier == 1 else quartz[3])
            d.line((15, 4, 18, 3, 21, 4), WHITE)
    elif k == 1:
        d.polygon([(3, 14), (4, 9), (11, 5), (14, 8), (18, 8), (21, 5), (28, 9), (29, 14), (24, 17), (23, 27), (9, 27), (8, 17)], c[0])
        d.polygon([(8, 9), (11, 6), (16, 11), (21, 6), (25, 9), (22, 25), (10, 25)], c[2])
        d.polygon([(9, 10), (15, 13), (14, 20), (10, 17)], c[3])
        d.line((10, 7, 16, 12, 22, 7), trim[4], 2)
        d.line((10, 17, 16, 20, 22, 17), c[1], 2)
        d.line((10, 20, 16, 23, 22, 20), c[3])
        d.rectangle((9, 23, 22, 26), bark[1])
        d.rectangle((13, 23, 18, 26), gold[3], gold[0])
        d.line((15, 24, 16, 24), bark[0])
        d.line((16, 12, 16, 19), trim[2])
        for x in (3, 21):
            d.polygon([(x, 15), (x + 1, 9), (x + 6, 7), (x + 8, 13)], c[2], c[0])
            d.line((x + 1, 12, x + 3, 9, x + 5, 9), c[4])
            d.line((x, 15, x + 7, 13), trim[3], 2)
        if tier == 2:
            shard(d, 16, 18, 3, 7, 0, quartz)
    elif k == 2:
        d.polygon([(7, 5), (24, 5), (26, 27), (18, 27), (16, 16), (13, 27), (5, 27)], c[1], c[0])
        d.rectangle((7, 4, 24, 8), bark[1], INK)
        d.rectangle((13, 4, 18, 8), gold[3], gold[0])
        d.line((15, 6, 16, 6), bark[0])
        d.line((9, 10, 8, 25), c[3], 3)
        d.line((20, 10, 21, 25), c[2], 3)
        for x in (6, 18):
            d.polygon([(x, 15), (x + 6, 15), (x + 7, 18), (x + 4, 21), (x, 19)], c[2], c[0])
            d.line((x + 1, 16, x + 5, 16), c[4])
            d.line((x, 24, x + 6, 24), trim[3], 2)
    else:
        for x, y in [(4, 8), (15, 5)]:
            d.polygon([(x, y), (x + 10, y), (x + 9, y + 12), (x + 13, y + 15), (x + 13, y + 19), (x, y + 19)], c[1], c[0])
            d.rectangle((x, y, x + 10, y + 4), c[2], c[0])
            d.line((x + 1, y + 1, x + 9, y + 1), trim[4])
            d.line((x + 2, y + 5, x + 2, y + 14), c[3], 2)
            d.line((x + 1, y + 10, x + 8, y + 10), trim[2], 2)
            d.point((x + 6, y + 10), WHITE)
            d.rectangle((x, y + 16, x + 13, y + 19), bark[0])
            d.line((x + 1, y + 16, x + 12, y + 16), trim[3])
            d.polygon([(x + 3, y + 15), (x + 8, y + 12), (x + 12, y + 15)], c[3])
            d.line((x + 7, y + 13, x + 10, y + 13), c[4])
    return outline(im)

def forge():
    im = canvas(96, 96)
    d = ImageDraw.Draw(im)

    def band(x, y, w, h, c):
        if w < 7:
            d.rectangle((x, y, x + w - 1, y + h - 1), c[1], c[0])
            d.line((x + 1, y + 1, x + 1, y + h - 2), c[3])
            return
        d.rectangle((x, y, x + w - 1, y + h - 1), c[0])
        d.rectangle((x + 1, y + 1, x + w - 3, y + h - 2), c[2])
        d.line((x + 1, y + 1, x + w - 3, y + 1), c[4])
        d.line((x + 2, y + h - 2, x + w - 2, y + h - 2), c[1])
        d.line((x + 3, y + 2, x + 3, y + h - 3), c[3])
        d.rectangle((x + w - 7, y + 2, x + w - 2, y + h - 2), c[1])
    band(39, 32, 18, 20, iron)
    band(36, 29, 24, 6, coal)
    band(37, 38, 22, 4, bronze)
    for j in range(7):
        w = min(29, 13 + j * 5)
        y = 44 + 6 * j
        x = 48 - w
        pos = x
        while pos < 48 + w:
            width = min(48 + w - pos, 9 if pos == x and j % 2 else 14)
            band(pos, y, width, 6, stone if (pos + j) % 3 else iron)
            pos += width
    for y in (53, 80):
        band(17, y, 62, 6, coal)
        for x in range(20, 78, 9):
            d.rectangle((x, y + 2, x + 2, y + 4), bronze[1])
            d.line((x, y + 2, x + 1, y + 2), gold[4])
    band(15, 86, 66, 7, iron)
    for i, c in enumerate([INK, bronze[2], bronze[3], coal[0], coal[1]]):
        x = 30 + i
        y = 60 + i
        d.rounded_rectangle((x, y, 96 - x, 92 - i), radius=11 - i, fill=c)
        d.rectangle((x, y + 11, 96 - x, 85), c)
    for y, c in [(81, hide[2]), (83, gold[2]), (85, coal[1])]:
        d.rectangle((35, y, 61, y + 2), c)
    for x, h in [(40, 9), (53, 12), (47, 17)]:
        for j, c in enumerate(['#d63416', '#ff8c09', '#ffdc45', '#fffbd2']):
            d.polygon([(x - 5 + j, 81), (x - 5 + j, 76 + j), (x - 2 + j, 75 + j), (x + 1, 81 - h + j * 3), (x + 2, 74 + j), (x + 5 - j, 76 + j), (x + 5 - j, 82)], c)
    for x in range(37, 62, 5):
        band(x, 80, 3, 8, coal)
    band(32, 86, 32, 4, coal)
    band(42, 50, 12, 12, bronze)
    d.polygon([(48, 51), (52, 56), (48, 60), (44, 56)], gold[3], hide[0])
    d.point((47, 55), WHITE)
    for x, y in [(34, 25), (46, 21), (56, 26), (50, 17)]:
        d.rectangle((x, y, x + 1, y + 2), gold[2])
        d.point((x, y), gold[4])
    return outline(im)

def build():
    tools, props, buildings = (Image.open(ROOT / (s + '.png')).convert('RGBA') for s in ('tools', 'props', 'buildings'))
    furnace = forge()
    ores = canvas(512, 80)
    items = canvas(256, 256)
    icons = {1: cut(props, 3, 64), 2: cut(props, 5, 64), 3: cut(tools, 4, 32), 4: cut(tools, 5, 32), 5: cut(props, 4, 64), 33: cut(tools, 3, 32), 62: cut(props, 7, 64)}
    for i in [0, 6, 7, 8, 9, 25, 26, 27, 28, 29]:
        icons[i] = resource(i)
    for i in range(8):
        ores.alpha_composite(mineral(i, True), (64 * i, 0))
        icons[i + 10] = mineral(i)
    for i, c in enumerate([copper, iron, bronze, silver, gold, titanium, alloy]):
        icons[i + 18] = ingot(c)
    for tier, start in enumerate([30, 34, 37]):
        for k in range(3):
            icons[start + k] = tool(k, tier)
    for i in range(12):
        icons[40 + i] = armor(i)
    for i in range(10):
        icons[52 + i] = cut(buildings, i, 96)
    icons[59] = cut(furnace, 0, 96)
    island = canvas()
    d = ImageDraw.Draw(island)
    for y, col in [(7, quartz[1]), (5, quartz[3]), (3, bark[1]), (0, gold[3]), (-2, leaves[1]), (-4, leaves[3])]:
        d.polygon([(3, 16 + y), (15, 10 + y), (28, 16 + y), (15, 22 + y)], col)
    d.line((10, 12, 14, 14, 20, 11), leaves[4])
    d.line((6, 22, 15, 26, 24, 22), WHITE)
    icons[63] = outline(island)
    assert set(icons) == set(range(64)) and len({im.tobytes() for im in icons.values()}) == 64
    for i, im in icons.items():
        x, y, r, b = im.getbbox()
        assert 0 < x < r < 32 and 0 < y < b < 32, (i, im.getbbox())
        items.alpha_composite(im, (32 * (i % 8), 32 * (i // 8)))
    for name, im in [('items', items), ('ores', ores), ('furnace', furnace)]:
        assert {a for _, a in im.getchannel('A').getcolors()} == {0, 255}
        im.save(ROOT / (name + '.png'))
        print(name, im.size, im.getbbox())
if __name__ == '__main__':
    build()
