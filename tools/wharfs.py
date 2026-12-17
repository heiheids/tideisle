"""独立水面设施，64px 方格内的 (32,32) 对应占地中心。连边位序：北东南西。"""
from pathlib import Path
from random import Random
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1]
INK, SHADE, EDGE = '#261e32', '#553043', '#894332'
GOLD, ROPE = '#ffe396', '#db9047'


def sprite(pier, mask):
    im = Image.new('RGBA', (64, 64))
    d = ImageDraw.Draw(im)
    rng = Random(731 + pier)
    n, e, s, w = (mask & bit for bit in (1, 2, 4, 8))
    horizontal = not pier and bool(e or w) and not (n or s)
    dx = 23 if pier or horizontal else 19
    dy = 18 if horizontal else 22
    l, r = 7 if w else 32-dx, 56 if e else 31+dx
    t, b = 7 if n else 32-dy, 56 if s else 31+dy
    def box(x, y, u, v, c):
        d.rectangle((x, y, u, v), c)
    def line(pts, c):
        d.line(pts, c)
    def post(x, y):
        h = 7 if pier else 10
        box(x-3, y-h, x+3, y+1, INK)
        box(x-2, y-h, x+2, y, SHADE)
        box(x-2, y-h, x, y, EDGE)
        box(x-2, y-h, x-2, y-1, ROPE)
        d.ellipse((x-3, y-h-2, x+3, y-h+2), GOLD, INK)
        box(x-1, y-h, x+1, y-h, EDGE)
        for k in (y-h+3, y-h+5):
            box(x-3, k, x+3, k, ROPE if pier else '#39bebb')
            box(x-2, k, x, k, GOLD if pier else '#a8ffee')
    def rope(x, y, u, v):
        for j, col in [(1, INK), (-1, SHADE), (0, GOLD)]:
            line([(round(x+(u-x)*i/16), round(y+(v-y)*i/16+4*i*(16-i)/64)+j) for i in range(17)], col)
    # 投影、潮湿的支承木和水线均在甲板之下；相连端不留挡板。
    if not s:
        box(l+1, b+2, r+1, b+5, (11, 40, 67, 104))
        for x in (l+3, r-3):
            box(x-2, b, x+2, b+6, INK)
            box(x-1, b, x, b+5, EDGE)
            line([(x-4,b+6),(x+1,b+6)], '#69d0d0')
            line([(x+2,b+5),(x+4,b+5)], '#c5fff6')
        box(l, b, r, b+3, INK)
        box(l+1, b, r-1, b+2, SHADE)
        box(l+2, b, r-2, b+1, EDGE)
    box(l,t,r,b,INK)
    # 码头为蜂蜜色长板；木桥使用横跨行进方向的红褐枕木。
    vertical = pier or horizontal
    def plank(x,y,u,v,c):
        if vertical:
            box(y,x,v,u,c)
        else:
            box(x,y,u,v,c)
    a,z,i,end = (t,b,l,r) if vertical else (l,r,t,b)
    colors = ['#ca7c3c','#df9043','#ce8240','#d88a43'] if pier else ['#aa5335','#bf673b','#b35e3b','#c87340']
    while i <= end:
        last = min(i+4,end)
        if last > i:
            plank(a,i,z,last-1,rng.choice(colors))
            plank(a,i,z,i,'#ffc86d' if pier else '#ef9e55')
            plank(a,last-1,z,last-1,'#a05433' if pier else '#823e32')
            for j in range(4):
                x = rng.randint(a+1,z-7)
                y = rng.randint(i,last-1)
                plank(x,y,x+rng.randint(1,6),y,rng.choice(['#ffb95e','#994a32','#e68b43']))
            for x in (a+5,z-5):
                plank(x,i+1,x,i+1,SHADE)
        i += 5
    for x in ([l] if not w else []) + ([r-2] if not e else []):
        box(x,t,x+2,b,INK); box(x+1,t,x+1,b,EDGE)
    if not n:
        box(l,t,r,t,INK)
    if not s:
        box(l,b,r,b,INK)
    if pier:
        # 救生圈和盘缆只在外沿，内侧连通时不侵占通道。
        if not s:
            for rad,c in [(5,INK),(4,'#fff0c4'),(2,INK),(1,SHADE)]:
                d.ellipse((32-rad,b-rad,32+rad,b+rad),c)
            for x,y in [(-4,-1),(2,-1),(-1,-4),(-1,2)]:
                box(32+x,b+y,34+x,b+y+2,'#ea4936')
        if not e:
            for rad,c in [(5,SHADE),(4,GOLD),(3,EDGE),(2,ROPE),(1,SHADE)]:
                d.ellipse((r-6-rad,t+10-rad,r-6+rad,t+10+rad),c)
            line([(r-6,t+14),(r-3,t+17),(r-4,t+20)], GOLD)
        for x,side in [(l+2,w),(r-2,e)]:
            for y,end in [(t+2,n),(b-2,s)]:
                if not side and not end:
                    post(x,y)
            if not side:
                # 深色铸铁系船羊角。
                box(x-2,31,x+2,36,INK); box(x-4,30,x+4,32,INK)
                box(x-3,30,x+3,30,'#b3d1cf'); box(x-1,33,x,35,'#67819a')
    else:
        pairs = []
        if horizontal or ((w or e) and (n or s)):
            if not n: pairs.append((l+3,t+2,r-3,t+2))
            if not s: pairs.append((l+3,b-2,r-3,b-2))
        for x,side in [(l+2,w),(r-2,e)]:
            if not side:
                pairs.append((x,max(t+3,13),x,b-3))
        for x,y,u,v in pairs:
            rope(x,y-7,u,v-7)
            if x == u:
                # 竖向扶绳向外弯，保留通路。
                side = -1 if x < 32 else 1
                line([(x,y-6),(x+side*2,y+3),(x+side*2,v-14),(u,v-6)],INK)
                line([(x,y-7),(x+side*2,y+2),(x+side*2,v-15),(u,v-7)],GOLD)
            post(x,y); post(u,v)
    return im


if __name__ == '__main__':
    atlas = Image.new('RGBA',(16*64,128))
    for j in range(2):
        for m in range(16):
            atlas.paste(sprite(j==0,m),(m*64,j*64))
    atlas.save(ROOT/'assets/wharfs.png')
    # 图集组合验证：孤立、横向混铺、纵向延伸和 65% 透明度放置预览。
    demo = Image.new('RGBA',(360,172),'#197f9c')
    d = ImageDraw.Draw(demo); rng = Random(654)
    for _ in range(450):
        x,y=rng.randrange(360),rng.randrange(172)
        d.line((x,y,x+rng.randrange(3,13),y),rng.choice(['#228ca7','#177995','#329db0']))
    for x,y,pier,m,ghost in [(44,48,1,0,0),(44,125,0,0,0),(120,48,1,2,0),(164,48,0,10,0),(208,48,0,10,0),(252,48,1,8,0),(120,125,1,2,0),(164,125,0,10,0),(208,125,0,10,0),(252,125,1,8,1),(318,39,1,4,0),(318,85,0,5,0),(318,131,0,1,0)]:
        im=sprite(pier,m)
        if ghost:
            im.putalpha(im.getchannel('A').point(lambda a: round(a*.65)))
        demo.alpha_composite(im,(x-32,y-32))
    (ROOT/'target').mkdir(exist_ok=True)
    demo.resize((1080,516),Image.Resampling.NEAREST).save(ROOT/'target/wharfs-preview.png')
