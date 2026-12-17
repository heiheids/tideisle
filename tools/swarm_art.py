"""地牢 64px 像素画共用笔刷。局部用色阶分块，整只生物只描一次外轮廓。"""
from math import sin, cos, tau
from PIL import Image, ImageDraw, ImageFilter

INK = '#231d36'
BONE = ('#836478', '#c6a398', '#edd4ad', '#fff1cd')
BRASS = ('#7f3e40', '#bc693d', '#eda94e', '#ffe498')
TIDE = ('#254671', '#297895', '#47bdbd', '#a1f5df')
PLUM = ('#392a53', '#614575', '#956093', '#da94a3')
RED = ('#642e48', '#a73f4a', '#d8654b', '#ffa56c')
GLOW = '#f8fff1'
SIDES = (-1, 1)


class Tile:
    def __init__(self, f):
        self.im = Image.new('RGBA', (64, 64))
        self.d = ImageDraw.Draw(self.im)
        self.f = f
        self.t = f * tau / 6
        self.bob = (0, -2, -2, 0, 2, 2)[f]
        self.sway = (2, 1, -1, -2, -1, 1)[f]

    def oval(self, x, y, w, h, c, edge=None):
        self.d.ellipse((x-w, y-h, x+w, y+h), c, edge)

    def poly(self, c, *pts, edge=None):
        self.d.polygon(pts, c, edge)

    def line(self, c, *pts, w=1):
        self.d.line(pts, c, w, joint='curve')

    def tube(self, ramp, width, *pts):
        self.line(INK, *pts, w=width+2)
        self.line(ramp[0], *pts, w=width)
        self.line(ramp[2], *((x, y-1) for x, y in pts), w=max(1, width-2))

    def shell(self, x, y, rx, ry, colors):
        """背光面略偏紫，左上主光，留右下反光边。"""
        a,b,c,d = colors
        self.oval(x, y, rx, ry, a, INK)
        self.oval(x, y-1, rx-1, ry-2, b)
        self.oval(x-1, y-ry//4, rx-2, max(1,ry*2//3), c)
        self.line(d, (x-rx//2, y-ry//2), (x-1, y-ry+2), w=2)
        self.line(b, (x+1,y+ry-1), (x+rx//2,y+ry-2))

    def jewel(self, x, y, r, colors=TIDE):
        top, left, bottom, right = (x,y-r-1),(x-r,y),(x,y+r+1),(x+r,y)
        self.poly(colors[0], top,left,bottom,right,edge=INK)
        self.poly(colors[2], (x,y-r), (x-r+1,y),(x,y+r-1),(x+r-1,y))
        self.poly(colors[1], (x,y),(x+r-1,y),(x,y+r))
        self.line(colors[3], (x-r+1,y),(x,y-r),(x,y))
        self.d.point((x-1,y-1),GLOW)

    def done(self):
        alpha = self.im.getchannel('A')
        edge = Image.new('RGBA', self.im.size, INK)
        edge.putalpha(alpha.filter(ImageFilter.MaxFilter(3)))
        edge.alpha_composite(self.im)
        return edge
