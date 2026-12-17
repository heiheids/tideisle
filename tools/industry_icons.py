"""python tools/industry_icons.py：生成 367–419 图标。使用 Pillow；48 逻辑像素画布。"""
from math import sin, cos, tau
from pathlib import Path
from random import Random
from PIL import Image, ImageDraw, ImageFilter

assets = Path(__file__).resolve().parents[1] / 'assets'
art = {}
ink, dark, steel, silver, white = '#191a31', '#354063', '#708bb1', '#bfdef0', '#fffceb'
brown, copper, gold, sun = '#783532', '#db622b', '#ffb62a', '#ffec80'
blue, teal, aqua, mint = '#173f67', '#05849a', '#21d8c5', '#c5ffe6'
red, lime, leaf = '#ef4240', '#b5ed33', '#278345'


def start():
    global im, d, b, l, p, e
    im = Image.new('RGBA', (48, 48))
    d = ImageDraw.Draw(im)
    b, l, p, e = d.rectangle, d.line, d.polygon, d.ellipse


def save(item):
    # 留足透明边，避免线性采样到邻格。
    out = Image.new('RGBA', im.size, ink)
    out.putalpha(im.getchannel('A').filter(ImageFilter.MaxFilter(3)))
    out.alpha_composite(im)
    art[item] = out.resize((96, 96), Image.Resampling.NEAREST)


def glint(x, y, r=2):
    l((x-r,y,x+r,y), white); l((x,y-r,x,y+r), white)


def circle(x, y, r, color, edge=None):
    e((x-r,y-r,x+r,y+r),color,edge)


def disc(x, y, r, c=steel, h=silver, s=dark):
    circle(x,y,r,s,ink); circle(x,y-1,r-1,h); circle(x,y,r-2,c)
    l((x-r+2,y-2,x-r+4,y-4),white)


def panel(x, y, w, h, mid=steel, hi=silver, shade=dark):
    b((x,y,x+w,y+h),shade,ink)
    b((x+1,y+1,x+w-2,y+h-2),mid)
    l((x+1,y+h-2,x+1,y+1,x+w-2,y+1),hi)
    d.point((x+1,y+1),white)


def drop(x, y, r, c, h):
    p([(x,y-2*r),(x-r,y),(x+r,y)],c,ink)
    circle(x,y,r,c,ink); p([(x,y-2*r+2),(x-r+1,y),(x+r-1,y)],c)
    e((x-r+2,y-r//2,x+r//2,y+r-2),h)
    l((x-r+3,y,x-2,y-r//2),white,2)


# 泥土、沙土、沙砾用颗粒大小与侧面颜色区分。
for id_, (s,m,h) in {367:('#702f28','#bc6334','#ffb95c'), 369:('#a75a2e','#e3a350','#fff090'), 370:('#674941','#bb9373','#f6ddb1')}.items():
    start(); rng=Random(id_)
    for x,y,r in [(21,20,11),(12,30,8),(22,32,11),(35,30,8),(6,39,3),(40,41,3)]:
        circle(x,y,r,s,ink);circle(x-1,y-2,r-2,m)
        for k in range(r):
            a=rng.randrange(-r//2,r//2+1); v=rng.randrange(-r//2,r//2+1)
            b((x+a-1,y+v-2,x+a+(id_==370),y+v-1),s if v>0 else h)
        l((x-r+2,y-2,x-1,y-r+2,x+2,y-r+2),h,2)
    save(id_)
start()
p([(5,15),(24,6),(42,15),(42,34),(24,43),(5,34)],'#9b552c',ink)
p([(6,16),(23,24),(23,41),(6,33)],'#da8340');p([(5,15),(24,6),(42,15),(24,24)],'#ffcc69',ink)
l((6,15,24,23,41,15),sun,2)
for x in range(8,41,4):
    y=24-abs(24-x)//2; l((x,y+1,x,y+x%5+2),'#ffcd77',2)
    b((x,y+8,x+1,y+9),brown);d.point((x+2,y+10),gold)
    l((x,y-4,x+1,y-4),copper)
glint(23,12); save(368)

# 大格使用同材质的四片小格，保留原始图样，右下角亮色格标与小地板区分。
base = Image.open(assets/'inventory.png').convert('RGBA')
orchard = Image.open(assets/'orchard.png').convert('RGBA')
for i, src in enumerate([*range(250,256),*range(353,360)]):
    sheet, n = (base, src) if i<6 else (orchard,src-319)
    x,y=n%16*96,n//16*96
    tile=sheet.crop((x,y,x+96,y+96)); tile=tile.crop(tile.getbbox())
    out=Image.new('RGBA',(96,96))
    if i<6:
        tile=tile.resize((44,44),Image.Resampling.LANCZOS)
        for x in (4,48):
            for y in (4,48):out.alpha_composite(tile,(x,y))
    else:
        tile.thumbnail((88,88),Image.Resampling.NEAREST)
        out.alpha_composite(tile,((96-tile.width)//2,(96-tile.height)//2))
    d=ImageDraw.Draw(out);d.rectangle((58,58,93,93),ink)
    for x in (62,77):
        for y in (62,77):
            d.rectangle((x,y,x+12,y+12),gold);d.line((x,y+12,x,y,x+12,y),white,2)
    art[371+i]=out

# 锄头、割胶刀：斜柄通过物品持握点 (16,31)。
for i, (s,m,h) in enumerate([('#423a4f','#928794','#ded4bd'),(brown,copper,'#ffca79'),(dark,steel,'#e3f6ff'),(blue,teal,aqua)]):
    start()
    for w,c in [(7,ink),(5,brown),(3,'#c77a36')]:l((7,41,35,10),c,w)
    l((6,40,34,9),sun);l((7,39,17,28),brown,4)
    for x in (7,10,13,16,22,25):l((x-2,47-x,x+1,50-x),gold,2)
    # 短套筒配窄而下弯的锄片，保留斜柄原握点。
    p([(27,13),(34,6),(39,10),(35,14),(18,9),(13,18),(9,17),(15,5)],s,ink)
    l((11,16,16,7,31,11,36,8),m,3)
    l((10,15,16,6,31,10,35,7),h)
    l((8,16,14,19),ink,4);l((8,16,14,19),h,2)
    l((29,12,34,7),h,2);d.point((32,11),gold)
    if i==3:glint(13,11,3);glint(40,7)
    save(384+i)
start();l((6,41,22,25),ink,8);l((6,41,22,25),copper,6);l((5,40,20,25),gold,2)
p([(18,22),(37,3),(43,5),(43,13),(33,23),(27,22),(24,29)],steel,ink)
p([(19,23),(36,5),(41,5),(30,18),(26,20),(23,26)],silver);l((21,21,37,5,41,5),white,2)
l((16,20,26,30),gold,3);drop(36,34,5,silver,white);save(398)

# 机械零件：滚珠、槽、齿形尽量做大，使快捷栏中仍可辨认。
start();disc(24,25,20);disc(24,22,19,silver,white,steel);circle(24,22,16,ink)
for i in range(10):
    a=tau*i/10;disc(round(24+13*cos(a)),round(22+13*sin(a)),4)
disc(24,22,10);circle(24,22,7,ink);circle(24,23,5,None,silver);circle(24,23,4,(0,0,0,0));glint(13,9);save(388)
start()
for a,z,w in [(41,9,10),(36,15,15),(31,21,23),(28,20,16),(17,31,20),(14,34,12)]:
    x=a; y=48-a
    for k,c in [(w,ink),(w-2,dark),(w-5,steel)]:l((x,y,48-z,z),c,k)
    l((x-w//4,y-w//4,48-z-w//4,z-w//4),silver,3)
    disc(48-z,z,w//2,steel if w<18 else copper,silver if w<18 else sun,dark if w<18 else brown)
l((12,36,7,41),silver,7);disc(7,41,4);glint(30,10);save(389)


def cog(x,y,r,c=gold,h=sun,s=copper):
    for off,tone in [(3,brown),(0,c)]:
        points=[]
        for i in range(40):
            a=tau*i/40; rr=r*(1 if i%4 in (1,2) else .77)
            points.append((round(x+rr*cos(a)),round(y+off+rr*sin(a))))
        p(points,tone,ink)
    for i in range(10):
        a=tau*(4*i+1)/40;l((x+r*.75*cos(a),y+r*.75*sin(a),x+r*.92*cos(a),y+r*.92*sin(a)),h,2)
    disc(x,y,int(r*.68),s,h,brown);disc(x,y,int(r*.44),c,h,s);circle(x,y,int(r*.22),dark,ink)


start();cog(24,22,20);glint(15,10,3);save(390)
start();l((8,40,21,27),dark,10);l((6,38,21,24),silver,5)
for i in range(5):
    x,y=14+i*5,34-i*5;r=10-i
    p([(x-r,y-r+2),(x+r-3,y+r),(x+r+5,y-6),(x+5,y-r-5)],dark,ink)
    l((x-r+1,y-r+2,x+1,y-r+1,x+r-3,y+r-3),steel,4)
    l((x-r+1,y-r+1,x+1,y-r,x+r-3,y+r-4),silver,2)
p([(32,9),(44,3),(39,16)],white,ink);glint(29,14);save(391)
start()
for i in range(14):
    a=tau*i/14
    p([(24+int(r*cos(a+t)),24+int(r*sin(a+t))) for r,t in [(13,-.15),(21,0),(15,.44),(13,.53)]],silver,ink)
disc(24,24,16,silver,white,steel);disc(24,24,11);disc(24,24,8,gold,sun,copper);circle(24,24,4,ink);glint(10,15);save(392)

# 油桶、液罐、焦炭和橡胶。
for n in (393,394):
    start();e((9,32,39,44),dark,ink);b((9,10,39,38),dark);b((11,10,31,38),steel);b((14,10,17,38),silver)
    for y in (12,31):l((8,y,15,y+3,33,y+3,40,y),ink,4);l((8,y-1,15,y+2,33,y+2,40,y-1),gold,2)
    e((8,4,40,15),silver,ink);e((11,6,37,13),ink if n==394 else steel,dark);e((15,7,21,9),white)
    if n==394:drop(24,25,6,ink,dark)
    else:l((20,23,28,23),silver,3)
    save(n)
for n,c,h in [(395,copper,gold),(396,teal,aqua)]:
    start();panel(8,5,17,13);b((13,9,21,13),(0,0,0,0));panel(28,5,9,8,c,h,brown)
    panel(6,12,35,31,c,h,brown if n==395 else blue);panel(10,16,27,22,dark,steel,ink)
    if n==395:p([(12,29),(27,16),(24,25),(34,25),(19,38),(22,29)],gold,sun)
    else:drop(24,29,7,teal,aqua)
    glint(10,13);save(n)
start();e((4,27,44,41),ink);e((8,25,41,35),dark);drop(23,25,11,ink,dark);l((14,24,16,20,18,19),silver,2);drop(39,16,4,ink,steel);save(397)
start();e((9,12,39,43),'#8f4225',ink);panel(8,14,32,21,'#bd6838',gold,brown)
for x in range(12,40,6):l((x,19,x,36),brown)
l((8,28,16,31,32,31,40,28),steel,3);e((7,12,41,25),brown,ink);e((9,15,39,24),white,silver)
drop(24,14,6,silver,white);l((15,21,15,27),white,3);save(399)
start()
for x,y in [(18,16),(33,22),(13,31),(29,35)]:
    p([(x-9,y-4),(x+1,y-10),(x+10,y-5),(x+9,y+6),(x-2,y+9),(x-10,y+4)],ink)
    p([(x-9,y-4),(x+1,y-9),(x+9,y-5),(x-1,y+1)],dark)
    p([(x-9,y-3),(x-2,y+2),(x-3,y+7),(x-9,y+3)],'#30304a');l((x-7,y-4,x,y-8,x+4,y-7),steel)
    l((x-6,y,x-5,y+3),copper);d.point((x-6,y),gold)
save(400)
start()
for y in (31,24,17):
    e((4,y-8,43,y+12),ink);e((5,y-10,42,y+7),dark,steel);e((12,y-7,35,y+4),ink);e((15,y-4,32,y+2),(0,0,0,0))
    l((8,y-5,14,y-8,22,y-9),silver,2)
    for x in range(10,40,6):l((x,y+5,x-2,y+9),steel)
save(401)
start();l((21,39,24,14),brown,6);l((20,39,23,14),gold,2);e((10,35,34,43),brown,ink);e((12,35,28,39),copper)
for x,y,s in [(5,11,1),(39,5,-1),(6,22,1),(43,16,-1),(21,3,1)]:
    p([(x,y),(x+13*s,y),(x+18*s,y+12),(x+5*s,y+9)],leaf,ink);l((x+3*s,y+2,x+14*s,y+8),lime,2)
drop(33,32,7,silver,white);save(402)
start();p([(4,15),(38,5),(44,32),(10,42)],dark,ink);l((6,17,39,8),silver,2);l((10,39,43,29),silver,2)
for i in range(3):l((9+12*i,28-4*i,16+12*i,26-4*i),gold,3)
save(403)

# 工业设备以分层铆接底座、黄铜管、青色指示灯统一轮廓；每台设备拥有不同的工作部件。
def baseplate():
    panel(4,35,39,8);panel(7,39,6,5);panel(34,39,6,5)
    for x in (7,39):circle(x,38,1,white)
    for x in range(16,33,5):l((x,40,x+2,37),gold,2)


def pipe(points):
    for w,c in [(7,ink),(5,copper),(2,gold)]:l(points,c,w,joint='curve')


def screen(x,y):
    panel(x,y,11,9,blue,steel,ink);l((x+2,y+5,x+4,y+5,x+5,y+2,x+7,y+6,x+9,y+4),aqua)


def lamp(x,y,c=aqua):
    circle(x,y,3,c,ink);d.point((x-1,y-1),white)


start();baseplate();panel(4,9,13,26,teal,aqua,blue);panel(34,13,9,22,teal,aqua,blue)
panel(12,11,7,14);panel(31,12,6,12);panel(18,15,14,6,copper,gold,brown);panel(19,13,5,10)
l((9,30,40,30),silver,3);panel(20,26,12,9);disc(25,30,4,gold,sun,copper);lamp(9,15);save(404)
start();baseplate();pipe((11,24,11,7,35,7,35,25));panel(5,15,17,21,copper,gold,brown);e((5,11,22,20),gold,ink)
for y in [19,26,32]:panel(4,y,19,3,copper,sun,brown)
panel(28,12,14,23,teal,mint,blue)
for y in (14,20,26):l((28,y+3,40,y),gold,3)
drop(35,29,4,blue,aqua);save(405)
start();panel(28,4,11,19,dark,steel,ink);panel(26,4,15,5);e((6,11,42,42),brown,ink);b((6,26,42,38),brown)
for y in (17,24,31):
    for x in range(11-(y%2)*3,38,10):panel(x,y,9,7,copper,'#ffa249',brown)
e((14,21,34,42),ink,steel);b((15,32,33,39),ink);p([(17,36),(19,29),(23,32),(26,24),(30,35),(26,39)],red);p([(21,36),(25,31),(27,37)],gold);baseplate();save(406)
start();panel(3,16,41,18);panel(3,12,41,15,dark,steel,ink)
for x in (8,18,28,38):disc(x,31,5);circle(x,31,1,ink)
for x in (7,19,31):l((x,14,x+6,19,x,24),gold,3)
save(407)
start();baseplate();panel(5,7,6,29);panel(37,7,6,29);panel(4,6,40,8,copper,gold,brown);panel(15,5,17,12)
for i in range(4):
    y=16+i*4;r=8-i*2;p([(23-r,y+1),(24+r,y-1),(23,y+8)],steel,ink);l((23-r,y+1,24+r,y-1),silver,2)
lamp(9,10);save(408)
start();baseplate();pipe((5,14,16,14,16,28,36,28,36,9));panel(3,9,5,11);panel(31,5,11,6)
disc(20,25,13,teal,aqua,blue);drop(20,27,6,blue,aqua);disc(17,10,7,silver,white,steel);l((17,11,20,7),red,2);save(409)
start();baseplate();panel(5,28,20,8,teal,aqua,blue);l((13,29,19,11,35,16),ink,10);l((13,29,19,11,35,16),copper,8);l((11,29,17,9,35,14),gold,3)
for x,y in [(13,28),(19,11),(34,16)]:disc(x,y,5);circle(x,y,2,ink)
l((32,19,28,25,33,31),dark,4);l((37,19,42,25,38,31),dark,4);lamp(11,32);save(410)
start();baseplate();panel(7,6,7,18);panel(5,4,11,5);panel(6,14,36,22,teal,aqua,blue);panel(8,17,19,16,dark,steel,ink)
for y in (20,24,28):l((11,y,22,y),silver,2)
p([(28,27),(37,16),(34,23),(40,23),(29,34),(32,27)],gold,sun);lamp(21,14);save(411)
start();baseplate();panel(8,8,32,28);panel(6,6,36,7,steel,silver,dark);panel(11,16,20,19,brown,copper,ink)
p([(14,29),(18,17),(21,25),(25,18),(28,29),(23,32)],red);p([(16,29),(21,25),(25,27),(23,31)],gold);l((17,30,24,30),white,2)
lamp(35,18);lamp(35,27,gold);save(412)
start();pipe((9,38,9,14,36,14));panel(3,31,13,7);panel(29,4,7,20);e((32,4,44,24),steel,ink);e((35,7,42,21),blue,ink);l((36,10,38,8),aqua,2);panel(3,19,13,5);save(413)
start()
for y in (27,20,13):
    for w,c in [(8,ink),(5,blue),(2,teal)]:d.arc((7,y-5,38,y+12),0,355,c,w)
l((33,30,41,39),blue,7);l((33,30,41,39),aqua,2);l((40,38,44,42),copper,4);p([(16,26),(27,13),(24,22),(31,22),(17,36),(20,26)],gold,sun);save(414)
start();panel(3,12,41,26,teal,aqua,blue);p([(3,12),(11,6),(37,6),(44,12)],aqua,ink)
for x in range(6,27,5):l((x,15,x,34),blue,2);l((x+1,15,x+1,34),aqua)
panel(26,14,16,21);l((34,15,34,33),ink);l((29,17,29,32),white);l((38,17,38,32),white);panel(30,23,7,5,gold,sun,copper)
for x in (3,39):
    for y in (11,34):panel(x,y,5,5)
save(415)
start();baseplate();panel(8,9,32,27,teal,aqua,blue);panel(10,12,28,21,dark,steel,ink)
for x,y,s,c in [(13,19,1,gold),(34,26,-1,aqua)]:
    l((x,y,x+s*18,y),c,3);l((x+s*14,y-4,x+s*19,y,x+s*14,y+4),c,3)
panel(15,4,18,6);lamp(20,7);lamp(28,7,gold);save(416)
start();baseplate();panel(6,7,36,29,teal,aqua,blue);panel(9,11,23,22,dark,steel,ink);cog(21,21,10);lamp(36,14);lamp(36,23,gold);panel(11,4,11,6);save(417)
start();baseplate();panel(8,26,32,10,red,'#ff9b50',brown);p([(9,10),(39,10),(35,27),(14,27)],aqua,ink)
p([(13,18),(37,18),(34,26),(15,26)],gold);l((13,11,17,23),white,2);panel(6,7,35,6);panel(17,3,14,5);lamp(31,31)
for x,y in [(21,20),(28,18)]:circle(x,y,4,red,copper);l((x,y-4,x+3,y-6),leaf,2)
save(418)
start();panel(4,4,39,39); b((7,7,40,40),ink)
for x in (8,25):
    for y in (8,25):
        b((x,y,x+14,y+14),brown)
        for j in range(3): l((x+1,y+3+j*5,x+13,y+3+j*5),'#b96339',2)
        l((x+7,y+11,x+7,y+6),leaf,2)
        p([(x+7,y+8),(x+2,y+6),(x+2,y+3),(x+6,y+4)],lime)
        p([(x+7,y+7),(x+9,y+2),(x+13,y+2),(x+12,y+6)],lime)
save(419)

# 图集按 ID 连续排列。写入前验证边距、去重和数量，防止物品错位。
# 火把：缠绳木柄和三层焰心。悬浮灯：铜环固定青金色灯芯。
start()
b((20,21,27,43),brown); b((21,23,23,42),copper)
for y in (21,25,29): b((17,y,30,y+2),gold,ink)
p([(13,16),(18,7),(19,13),(26,3),(27,12),(32,8),(35,18),(30,24),(18,24)],red)
p([(16,18),(23,11),(22,16),(28,10),(32,19),(28,23),(19,22)],gold)
p([(20,21),(26,14),(28,21),(24,24)],white);save(420)
start()
e((18,4,29,14),gold,ink);e((21,7,26,11),ink)
p([(24,8),(41,17),(37,32),(24,43),(11,32),(7,17)],blue,ink)
p([(24,11),(37,18),(33,32),(24,38),(15,32),(11,18)],teal)
p([(24,13),(32,23),(24,36),(16,23)],mint,white)
e((4,16,43,32),None,ink,5);e((4,16,43,32),None,gold,3)
l((7,21,12,18,20,17),sun,2);glint(26,21,4);glint(38,11);save(421)
# 图集最后一排的空位留给蔬果。植物画法与种袋由 crops.py 统一维护。
from crops import produce_icon
for i in range(6):
    art[422+i]=produce_icon(i%3,i<3)
assert sorted(art) == list(range(367,428))
assert len(set(tile.tobytes() for tile in art.values())) == len(art)
atlas=Image.new('RGBA',(16*96,4*96))
for n,tile in sorted(art.items()):
    x,y,u,v=tile.getbbox()
    assert min(x,y,96-u,96-v)>=2, (n,tile.getbbox())
    i=n-367;atlas.alpha_composite(tile,(i%16*96,i//16*96))
atlas.save(assets/'industry.png',optimize=True)
