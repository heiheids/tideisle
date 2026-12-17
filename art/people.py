"""Original Tide Isle residents. Run with Python + Pillow; no external assets."""
from pathlib import Path
from PIL import Image, ImageDraw

W, H = 32, 40
OUT = Path(__file__).resolve().parents[1] / 'assets' / 'people.png'
INK = '#2b2037'
CREAM = '#fff3cd'
GOLD = '#ffc451'
HAIR = ['552c38 8d4331 bb6037 ee9553','48283a 683537 924739 c96640',
        'a85238 d58237 faba45 fff38b','242137 353151 484771 7474a0']
SKIN = ['cd6b52 f59c67 ffca8b ffe1a8', '9b4c42 d77a4c ed9962 ffc381',
        'cf6757 f6a271 ffd196 ffe7b2','c76a5d f69c78 ffc59a ffdeb2']
CLOTH = ['18405a 14637d 269eaa 66ded0','753441 a84037 d85b32 ff9950',
         '923458 c23e55 f15c66 ff9990','413166 5851a0 7479d3 adb4fc']
# Hand drawn crown and bangs: . transparent / 1 shadow through 4 glints.
FRINGES = ['''
........33...33......
.........33332.......
.....333334333333....
...333444333333233...
..33443333322333332..
..343332333323333322.
.3333232333222333322.
.33223323322332332222
.3223323322233222222.
22233233221223212222.
.22322322...122.1222.
.2221121.....1...1222
.12...1...........12.
.12...............11.
.1................1..
''','''
......33333333......
....334444333333....
..3334333333233332..
.334333333322333322.
.343332233333223322.
33332233322223332222
33223332211111222222
32233221......122222
222221..........1222
22211............122
222..............122
121..............121
11................11
''','''
.......333333.......
....333333333333....
...33444433334333...
..3444433333334433..
.344333333233333433.
.343333332233333333.
34333333222333233333
34333233212333323333
333323322.1233322332
33233322...123332332
3333321......1233232
332221.........12232
332..............232
232..............232
232..............232
222..............222
''','''
......33333333......
....333333333333....
...33332233333333...
..3322333333332233..
.332333333233332233.
.333334333233333333.
33444334332334434333
34433333332333334433
33333233332333233333
33333233322333233333
33232233222333223233
332221111.1111122223
332..............233
233..............332
233..............332
232..............232
22................22
''']


def palette(s):
    return ['#' + v for v in s.split()]


def sprite(n, step, *, celebrate=False):
    hair, skin, fabric = (palette(p[n]) for p in (HAIR, SKIN, CLOTH))
    a,b,c,d = hair
    s,t,u,v = skin
    j,k,l,m = fabric
    img = Image.new('RGBA', (W,H))
    bob = int(step != 0)
    layer = None

    def start():
        nonlocal layer
        layer = Image.new('RGBA', img.size)

    def end(edge=INK):
        if edge:
            alpha = layer.getchannel('A')
            cross = Image.new('L', img.size)
            for x,y in [(1,0),(-1,0),(0,1),(0,-1)]:
                cross.paste(255,(x,y,x+W,y+H),alpha)
            img.paste(edge,(0,0,W,H),cross)
        img.alpha_composite(layer)

    def r(x,y,w,h,col):
        ImageDraw.Draw(layer).rectangle((x,y,x+w-1,y+h-1),col)

    def mask(x,y,rows,colors):
        for iy,row in enumerate(rows.strip().splitlines()):
            for ix,ch in enumerate(row):
                if ch != '.':
                    r(x+ix,y+iy,1,1,colors[int(ch)-1])

    # Hair behind the shoulders: long sunlit waves / high side knot.
    start()
    if n==2:
        for x in [6,21]:
            r(x,12+bob,5,13,b);r(x,18+bob,2,7,c)
            r(x+step,23+bob,5,4,b);r(x+step+1,26+bob,3,2,a)
            r(x+step,24+bob,2,1,d)
    if n==3:
        r(5,14+bob,22,9,b);r(7,22+bob,18,3,a)
        r(21,2+bob,6,8,b);r(20,3+bob,8,5,c);r(22,3+bob,3,1,d)
        r(21,6+bob,5,2,'#ec5171');r(23,5+bob,2,2,'#ff9384')
    end()
    # Boots: alternating lifted heel and planted toe.
    for side in (-1,1):
        lift = 2 if side*step == -1 else 0
        x = 13 if side<0 else 18
        if lift: x -= side
        y = 37-lift
        start()
        r(x-2,29,5,y-29,'#443753');r(x-1,30,3,4,'#64526b' if n<2 else CREAM)
        r(x-2,y-3,5,3,'#9c4a38');r(x-2,y-3,5,1,'#d17a44')
        r(x-2+min(side,0),y-1,6,2,'#71373a');r(x-2+min(side,0),y-1,3,1,'#e08949')
        if side*step==1:r(x-2,y-2,4,1,'#fdad5a')
        end()
    # Torso, belt, sailor collar and individual outfits.
    start()
    y = 21+bob
    r(10,y,12,10,k);r(11,y,10,8,l);r(11,y,2,6,m)
    if n<2:
        r(10,y+8,12,2,'#723539');r(11,y+8,10,1,'#b46839');r(15,y+8,2,2,GOLD)
        if n==0:
            r(14,y,4,8,CREAM);r(13,y+3,1,5,k);r(18,y+3,1,5,k)
            for i in range(8):r(19-i,y+i,2,1,'#843f39')
            r(11,y+6,4,3,'#c7763d');r(12,y+7,2,1,GOLD)
        else:
            r(12,y+4,8,4,'#375474');r(12,y+1,2,5,'#426888');r(18,y+1,2,5,'#426888')
            for x in (12,18):r(x,y+4,2,1,GOLD)
            r(14,y+6,4,1,'#7490a4')
    else:
        r(9,y+8,14,3,k);r(10,y+7,12,3,l)
        for x in (11,14,18):r(x,y+7,1,3,m)
        r(10,y+10,12,1,CREAM);r(10,y+5,12,2,j);r(11,y+5,10,1,GOLD)
        if n==2:r(13,y+7,6,3,'#fff0c9');r(14,y+8,1,2,'#ffcd9c')
        else:
            for i in range(5):r(12+i,y+i,2,1,CREAM);r(19-i,y+i,2,1,'#86e5d4')
            r(15,y+5,3,2,'#38bfaf')
    if n in (0,2):
        r(11,y,10,2,'#c63640' if n==0 else CREAM);r(13,y+2,6,1,'#fb6542' if n==0 else CREAM)
        r(15,y+2,2,2,GOLD if n==0 else '#24a692')
    end()
    # Arms counter-swing relative to the feet.
    for side in (-1,1):
        swing = side*step
        x = (7 if side<0 else 21) - (side if swing<0 else 0)
        top = y+1; bottom = 30-swing
        start()
        r(x,top,4,bottom-top,k);r(x,top,3,4,l);r(x,top+1,1,2,m)
        r(x,bottom-4,4,1,CREAM);r(x,bottom-3,4,3,t);r(x,bottom-3,3,2,v)
        if swing<0:r(x+1,bottom-4,2,1,v)
        if celebrate:
            # Pivot the very same cuff and hand about the shoulder, not the fish.
            layer = layer.rotate(side * 51, center=(x+2,top+1), resample=Image.Resampling.NEAREST)
        end()
    # Face and ears.
    start()
    r(8,9+bob,16,10,t);r(9,10+bob,14,10,u);r(11,19+bob,10,2,u)
    r(10,12+bob,12,6,v);r(12,18+bob,8,2,v)
    for x in (6,23):r(x,14+bob,3,4,t);r(x,14+bob,3,2,u)
    end()
    start()
    for x in (11,19):
        r(x,14+bob,2,3,INK);r(x,16+bob,2,1,('#326b72','#754438','#24828a','#82486e')[n])
        r(x,14+bob,1,1,'#ffffff');r(x-1,13+bob,3,1,INK)
        if n>=2:r(x+(2 if x>15 else -1),13+bob,1,1,INK)
        r(x+(-2 if x<15 else 2),17+bob,2,1,'#f68472')
    r(15,18+bob,2,1,'#ad5447')
    if n==1:
        mask(8,16+bob,'''1..............1
12....2222....21
1222233333322221
.12233111133221.
..122233332221..
....12222221....
......1111......''',hair)
        r(15,17+bob,2,1,u)
    end(None)
    start()
    mask(6,(2,3,2,1)[n]+bob,FRINGES[n],hair)
    end(a if n==2 else INK)
    if n>=2:
        start()
        if n==2:
            mask(21,8+bob,'.11.11.\n1221221\n.12321.\n1221221\n.11.11.', ['#cb3f48','#ff8370',GOLD])
        else:
            r(6,11+bob,6,1,GOLD);r(7,10+bob,4,1,CREAM);r(8,12+bob,2,2,'#50ddd0')
            r(6,17+bob,1,3,GOLD);r(5,19+bob,3,2,'#65e5d2')
        end(None)
    return img


if __name__ == '__main__':
    atlas = Image.new('RGBA',(3*W,4*H))
    for row in range(4):
        for col,pose in enumerate([0,1,-1]):
            frame = sprite(row,pose)
            assert frame.getbbox()[3] == 39
            atlas.paste(frame,(W*col,H*row))
    OUT.parent.mkdir(parents=True,exist_ok=True)
    atlas.save(OUT)
    celebration = Image.new('RGBA', (W, 4*H))
    for row in range(4):
        celebration.paste(sprite(row, 0, celebrate=True), (0, row*H))
    celebration.save(OUT.with_name('celebration.png'))
