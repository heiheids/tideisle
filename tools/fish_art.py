"""Shared 48px pixel-art canvas. Run `python tools/fish_art.py` for all five atlases."""
from pathlib import Path
from random import Random
from PIL import Image, ImageDraw, ImageFilter

INK = '#151b32'
WHITE = '#fffde5'
AQUA = '#9dffed'
GOLD = '#ffcb3b'
SHEETS = ('freshwater', 'coast', 'reef', 'offshore', 'abyss')


def mix(a, b, amount=.5):
    return '#' + ''.join(f'{round(int(a[i:i+2],16)*(1-amount)+int(b[i:i+2],16)*amount):02x}'
                         for i in (1, 3, 5))


def dot(d, x, y, r, color, edge=None):
    if not r:
        d.point((x, y), color)
    else:
        d.ellipse((x-r, y-r, x+r, y+r), color, edge)


def eye(d, x, y, r=2, iris='#ffc955'):
    dot(d, x, y, r+1, INK)
    dot(d, x, y, r, iris)
    if r==2:
        d.rectangle((x-1,y-1,x+1,y+1),'#080e20')
    else:
        dot(d, x, y, r-1, '#080e20')
    d.point((x-1, y-1), 'white')


def curve(points, x):
    for (a, b), (c, e) in zip(points, points[1:]):
        if x <= c:
            return round(b+(e-b)*(x-a)/(c-a))
    return points[-1][1]


class Fish:
    def __init__(self, species, palette):
        self.im = Image.new('RGBA', (48, 48))
        self.d = ImageDraw.Draw(self.im)
        self.rng = Random(species)
        self.back, self.side, self.fin, self.belly = ['#'+c for c in palette.split()]
        self.lit = mix(self.side, WHITE, .58)
        self.deep = mix(self.side, self.back, .57)

    def fan(self, points, color=None, rays=0):
        """First vertex is the root; second and third span the rayed leading edge."""
        color = color or self.fin
        shade, light = mix(color, INK, .5), mix(color, WHITE, .47)
        self.d.polygon(points, color, shade)
        a, b = points[1:3]
        for j in range(1, rays+1):
            end = tuple(round(x+(y-x)*j/(rays+1)) for x, y in zip(a, b))
            self.d.line([points[0], end], shade)
        self.d.line(points[:2], light)

    def tail(self, kind, x=35, y=24, h=8, color=None):
        if kind == 'round':
            self.fan([(x-2,y),(41,y-h),(44,y-h+2),(45,y+1),(43,y+h-1),(40,y+h),(x,y+2)], color)
            self.d.line((x,y,43,y-2), self.deep)
            self.d.line((x,y,43,y+2), self.deep)
            return
        fork = {'fork': 39, 'crescent': 37, 'fan': 43, 'notch': 41}[kind]
        for s in (-1, 1):
            self.fan([(x-2,y),(45,y+s*h),(43,y+s*(h//2)),(fork,y),(x-2,y)],color,1)
        self.d.line((x-2,y,fork,y),color or self.fin)

    def body(self, profile, gill, pattern=None, scales=0):
        """Knots are (x, upper y, lower y). Follow the local flank even on bent bodies."""
        self.gill = gill
        self.start, self.end = profile[0][0], profile[-1][0]
        top = [(x,t) for x,t,b in profile]
        low = [(x,b) for x,t,b in profile]
        self.cols = {x:(curve(top,x),curve(low,x)) for x in range(self.start,self.end+1)}
        skin = Image.new('RGBA', self.im.size)
        d = ImageDraw.Draw(skin)
        shade = mix(self.belly, self.deep, .47)
        for x,(t,b) in self.cols.items():
            for threshold,col in [(0,self.back),(.16,self.deep),(.31,self.side),(.58,mix(self.side,self.belly,.38)),(.71,self.belly),(.93,shade)]:
                d.line((x,t+round(threshold*(b-t)),x,b),col)
            if b-t >= 5:
                d.point((x,t),self.back)
                if self.start+3 < x < self.end-4 and x%11 not in (1,2):
                    d.point((x,t+1),mix(self.side, WHITE, .28))
        mask = skin.getchannel('A')
        # Staggered catchlights paired with crescent shadows, not a uniform grid.
        if scales:
            for x,(t,b) in self.cols.items():
                if x <= gill+1: continue
                for j in range(-5,6):
                    if (x+2*(j%2))%scales: continue
                    y = (t+b)//2 + j*(scales-1)
                    if t+2 <= y < b-1 and self.rng.random() < .82:
                        d.point((x,y-1), self.lit)
                        d.point((x+1,y), self.deep if scales>3 else self.side)
                        if scales>3: d.point((x,y+1),self.deep)
        if pattern: pattern(d)
        self.im.paste(skin,(0,0),mask)
        if gill:
            t,b = self.cols[gill]
            y = (t+b)//2
            self.d.line([(gill-1,t+2),(gill,y),(gill-1,b-2),(gill-3,b-1)],self.back)
            self.d.line((gill-2,y,gill-3,b-3),self.lit)

    def face(self, x, y, mouth=24, r=2, iris='#ffc955', jaw=5):
        a = self.start
        self.d.line([(a,mouth),(a+2,mouth+1),(a+jaw,mouth)], INK)
        self.d.line((a+1,mouth+2,a+3,mouth+2),self.belly)
        self.eye = (x,y,r,iris)

    def pec(self, w=7, h=4, color=None):
        x = self.gill
        t,b = self.cols[x]
        y = (t+b)//2+1
        self.fan([(x,y),(x+w,y+h-2),(x+w-2,y+h),(x+2,y+2)],color,1)

    def finish(self, tilt=0):
        # Integer-column tilt keeps single pixel speculars intact, unlike a bitmap rotation.
        im = Image.new('RGBA',(64,80))
        for x in range(48):
            im.paste(self.im.crop((x,0,x+1,48)),(x+8,16+round((24-x)*tilt)))
        # Draw the iris after posing so it stays circular even on slender tilted fish.
        if hasattr(self,'eye'):
            x,y,r,iris = self.eye
            eye(ImageDraw.Draw(im),x+8,y+16+round((24-x)*tilt),r,iris)
        border = Image.new('RGBA', im.size, INK)
        border.putalpha(im.getchannel('A').filter(ImageFilter.MaxFilter(3)))
        border.alpha_composite(im)
        crop = border.crop(border.getbbox())
        assert max(crop.size)<=46, crop.size
        tile = Image.new('RGBA',(48,48))
        tile.alpha_composite(crop,((48-crop.width)//2,(48-crop.height)//2))
        return tile.resize((96,96),Image.Resampling.NEAREST)


def atlas(name, draw):
    result = Image.new('RGBA',(576,384))
    seen = set()
    for i in range(24):
        tile = draw(i)
        assert tile.size==(96,96) and all(2<=p<=94 for p in tile.getbbox()), i
        assert tile.getchannel('A').histogram()[255]>500, i
        seen.add(tile.tobytes())
        result.paste(tile,(i%6*96,i//6*96))
    assert len(seen)==24
    result.save(Path(__file__).resolve().parents[1]/'assets'/f'{name}.png')


if __name__ == '__main__':
    from importlib import import_module
    for name in SHEETS:
        atlas(name, import_module(name).draw)
