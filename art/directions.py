"""Build the 4-way actor sheet using the original Tide Isle palette.
Run with Python + Pillow. The original front sprite is copied byte-for-byte.
Rows: hero * 4 + (south, west, east, north); columns: idle, stride A, stride B.
"""
import sys
from pathlib import Path
from PIL import Image, ImageDraw, ImageOps

sys.dont_write_bytecode = True
from people import W, H, INK, CREAM, GOLD, CLOTH, SKIN, HAIR, FRINGES, palette

ASSETS = Path(__file__).resolve().parents[1] / 'assets'
TEAL = '#50ddd0'
FLOWER = '.11.11.\n1221221\n.12321.\n1221221\n.11.11.'


class Cell:
    """One-pixel cross outlines keep the silhouettes readable at native size."""
    def __init__(self):
        self.img = Image.new('RGBA', (W, H))
        self.clear()

    def clear(self):
        self.layer = Image.new('RGBA', (W, H))
        self.draw = ImageDraw.Draw(self.layer)

    def put(self, edge=INK):
        if edge:
            alpha = self.layer.getchannel('A')
            for x, y in ((-1, 0), (1, 0), (0, 1), (0, -1)):
                self.img.paste(edge, (x, y, W+x, H+y), alpha)
        self.img.alpha_composite(self.layer)
        self.clear()

    def r(self, x, y, width, height, color):
        self.draw.rectangle((x, y, x+width-1, y+height-1), color)

    def mask(self, x, y, pattern, colors):
        for yy, row in enumerate(pattern.strip().splitlines()):
            for xx, c in enumerate(row):
                if c != '.':
                    self.draw.point((x+xx, y+yy), colors[int(c)-1])


def actor(n, direction, step, original):
    if direction == 0:
        return original.copy()
    tile = Cell()
    r, put = tile.r, tile.put
    hair = palette(HAIR[n])
    a, b, c, d = hair
    s, t, u, v = palette(SKIN[n])
    j, k, l, m = palette(CLOTH[n])
    bob = int(step != 0)
    y = 21 + bob
    cap = (2, 3, 2, 1)[n] + bob
    crown = FRINGES[n].strip().splitlines()
    hair_edge = a if n == 2 else INK

    def knot(x, yy):
        tile.mask(x, yy, '''.22222.
2334432
3433332
3333222
2322321
.22121.
..111..''', hair)
        r(x+1, yy+5, 6, 2, '#ec5171')
        r(x+2, yy+4, 2, 2, '#ff9384')
        put()

    if direction == 3:
        # Reuse the original gait, sleeve lengths and skirt geometry. Redraw the
        # back seams, collar, boot heels, suspenders and rear strap on top.
        tile.img.paste(original.crop((0, y+1, W, H)), (0, y+1))
        for side in (-1, 1):
            lift = 2 if side*step == -1 else 0
            x = (13 if side < 0 else 18) - (side if lift else 0)
            r(x-2, 36-lift, 5, 1, '#9c4a38')
            r(x-1, 36-lift, 2, 1, '#c66943')
        r(11, y-1, 10, 9, k)
        r(12, y, 8, 8, l)
        if n < 2:
            r(11, y+8, 10, 2, '#723539')
            r(12, y+8, 8, 1, '#b46839')
            if n == 0:
                for i in range(8):
                    r(11+i, y+i, 2, 1, '#843f39')
                r(16, y+6, 4, 3, '#ca743e'); r(17, y+6, 2, 1, GOLD)
                r(11, y, 10, 2, '#c63640'); r(13, y+2, 6, 1, '#fb6542')
            else:
                for i in range(5):
                    r(11+i, y+i, 2, 1, '#426888'); r(19-i, y+i, 2, 1, '#375474')
                r(11, y+5, 10, 3, '#375474'); r(13, y+5, 6, 1, '#7490a4')
        else:
            r(11, y+5, 10, 2, j); r(12, y+5, 8, 1, GOLD)
            r(11, y+7, 10, 3, l)
            for x in (12, 15, 18):
                r(x, y+7, 1, 3, m)
            r(14, y+5, 4, 2, CREAM if n == 2 else TEAL)
        put(None)
        # Shape the nape with a stepped edge and clusters of individual locks.
        tile.mask(6, cap, '\n'.join(crown[:7]), hair)
        for i in range(7, 20-cap+bob):
            inset = max(0, (i+cap-bob-13)//2)
            r(6+inset, cap+i, 20-2*inset, 1, c if i < 10 else b)
        for x in (7, 10, 14, 18, 21, 23):
            h = 4+(x*5+n)%4
            r(x, cap+7, 2, h, c)
            r(x, cap+6+h, 1, 2, b)
        if n < 2:
            for x in range(9, 23):
                h = (x*7+n)%3
                r(x, 17+bob-h, 1, 3+h, a)
                if h == 1:
                    r(x, 20+bob, 1, 1, a)
            r(12, 19+bob, 8, 2, b)
            for x in (12, 15, 18):
                r(x, 19+bob, 1, 2, a)
        else:
            # Two lengths and distinctly different tips: drifting curls vs bob.
            for i in range(20):
                x = 6+i
                end = (26-abs(10-i)//5 + (i//3)%2 if n == 2 else 24-abs(10-i)//4) + bob
                shade = (b, c, c, b, a)[i % 5]
                r(x, 13+bob+(i%3), 1, end-13-bob-(i%3), shade)
                r(x, end-2, 1, 3, a if i%4 == 0 else b)
                if n == 2:
                    r(x+step, end-1, 1, 2, b)
                    if i%5 in (1, 2): r(x+step, end-2, 1, 1, d)
            if n == 3:
                r(8, 15+bob, 16, 2, c)
                for x in (9, 12, 17, 22): r(x, 14+bob, 1, 4, b)
        put(hair_edge)
        if n == 3:
            knot(5, 2+bob)
        if n == 2:
            tile.mask(5, 8+bob, FLOWER, ['#cb3f48', '#ff8370', GOLD]); put(None)
        return tile.img

    # West profile. East faces the other way but has its own visible accessories.
    # Boots and forearms swing in opposing arcs. The leading toe is grounded.
    def boot(near):
        motion = step if near else -step
        x = 16-motion*4+(1 if not near else -1)
        lift = 2 if motion < 0 else 0
        sole = 37-lift
        r(13, 29, 6, 3, '#443753')
        r((x+16)//2-2, 31, 5, 3, '#64526b' if near else '#443753')
        r(x-2, 32, 5, 3, CREAM if n >= 2 else '#64526b')
        r(x-2, sole-3, 5, 4, '#9c4a38' if near else '#71373a')
        r(x-2, sole-3, 5, 1, '#d17a44' if near else '#9c4a38')
        r(x-4, sole-1, 7, 2, '#71373a')
        r(x-4, sole-1, 4, 1, '#e08949' if near else '#9c4a38')
        put()

    def arm(near):
        swing = step if near else -step
        x = 15 if near else 12
        for i in range(6):
            xx = x+(swing*i*4)//5
            r(xx, y+i, 4, 2, k if near else j)
            if near: r(xx, y+i, 2, 1, l)
        r(x, y+1, 2, 2, m if near else k)
        xx = x+swing*5
        r(xx, y+5, 4, 1, CREAM)
        r(xx, y+6, 4, 3, t)
        r(xx, y+6, 3, 2, v if near else u)
        put()

    if n >= 2:
        end = 27 if n == 2 else 23
        r(20, 11+bob, 6, end-11, b); r(23, 12+bob, 3, end-13, c)
        r(26, 14+bob, 1, end-16, b)
        if n == 2:
            r(21+step, 24+bob, 6, 4, b); r(23+step, 25+bob, 3, 1, d)
            r(21+step, 27+bob, 4, 2, a)
        put(hair_edge)
    arm(False)
    boot(False); boot(True)
    r(11, y-2, 10, 12, k); r(11, y, 7, 8, l); r(11, y+1, 2, 7, m)
    if n < 2:
        r(11, y+8, 10, 2, '#723539'); r(11, y+8, 8, 1, '#b46839')
        if n == 0:
            r(11, y, 3, 7, CREAM); r(10, y, 10, 2, '#c63640')
            r(10, y+1, 3, 2, '#fb6542'); r(12, y+6, 4, 3, '#ca743e')
        else:
            r(11, y+4, 9, 4, '#375474'); r(12, y, 2, 5, '#426888')
            r(12, y+4, 2, 1, GOLD)
    else:
        r(11, y, 3, 4, CREAM if n == 2 else TEAL)
        r(11, y+5, 10, 2, j); r(11, y+5, 8, 1, GOLD)
        r(10, y+8, 12, 3, k); r(11, y+7, 9, 3, l)
        for x in (11, 14, 17): r(x, y+7, 1, 3, m)
        r(11, y+10, 10, 1, CREAM)
    put(); arm(True)
    # Rounded cheek, catchlight and ear.
    r(7, 10+bob, 15, 9, t); r(7, 11+bob, 13, 8, u)
    r(8, 12+bob, 11, 8, v); r(9, 19+bob, 8, 2, u)
    r(6, 16+bob, 2, 2, u); r(8, 18+bob, 2, 1, '#ad5447')
    put()
    r(9, 13+bob, 3, 1, INK); r(9, 14+bob, 2, 3, INK)
    r(9, 14+bob, 1, 1, '#ffffff'); r(9, 16+bob, 2, 1, ('#326b72', '#754438', '#24828a', '#82486e')[n])
    r(12, 17+bob, 2, 1, '#f68472')
    if n == 1:
        tile.mask(6, 16+bob, '''...........22
.222.....2222
2333222223322
.112233333221
.22222222211.
..22222211...
...11111.....''', hair)
    put(None)
    tile.mask(6, cap, '\n'.join(crown[:7]), hair)
    for i, row in enumerate(crown[7:]):
        tile.mask(6, cap+7+i, row[:max(0, 8-i)], hair)
    for i in range(7, 20+bob-cap):
        x = 13+min(5, (i-6)//2)
        end = 26-max(0, (i+cap-bob-14)//2)
        r(x, cap+i, end-x, 1, c if i < 11 else b)
    r(15, 11+bob, 3, 5, b); r(16, 12+bob, 1, 4, c)
    r(18, 8+bob, 2, 5, b); r(20, 9+bob, 2, 6, c)
    r(23, 8+bob, 1, 4, b); r(22, 14+bob, 2, 4, a)
    if n < 2:
        r(20, 18+bob, 3, 3, a); r(19, 19+bob, 2, 2, b)
    else:
        r(20, 15+bob, 5, 6, b); r(21, 14+bob, 2, 7, c)
        r(14, 12+bob, 2, 6, b); r(14, 13+bob, 1, 3, c)
    put(hair_edge)
    r(17, 15+bob, 3, 4, t); r(17, 15+bob, 3, 2, u); r(18, 16+bob, 1, 1, s)
    put(None)
    if n == 2 and direction == 2:
        tile.mask(15, 8+bob, FLOWER, ['#cb3f48', '#ff8370', GOLD]); put(None)
    if n == 3:
        knot(21 if direction == 2 else 23, 2+bob)
        if direction == 1:
            r(12, 10+bob, 5, 1, CREAM); r(12, 11+bob, 6, 1, GOLD)
            r(14, 12+bob, 2, 2, TEAL)
        r(18, 18+bob, 1, 2, GOLD); r(17, 20+bob, 3, 2, TEAL)
        put(None)
    return ImageOps.mirror(tile.img) if direction == 2 else tile.img


if __name__ == '__main__':
    atlas = Image.new('RGBA', (3*W, 16*H))
    front = Image.open(ASSETS / 'people.png').convert('RGBA')
    for character in range(4):
        for direction in range(4):
            frames = set()
            for column, step in enumerate((0, 1, -1)):
                x, y = column*W, character*H
                source = front.crop((x, y, x+W, y+H))
                image = actor(character, direction, step, source)
                bbox = image.getbbox()
                assert bbox[0] > 0 and bbox[2] < W and bbox[3] == 39, (character, direction, step, bbox)
                frames.add(image.tobytes())
                atlas.paste(image, (x, (character*4+direction)*H))
            assert len(frames) == 3
    atlas.save(ASSETS / 'directions.png')
