"""Tide Isle original building and inventory sprites. Run with Python + Pillow.
All building indices use the same base anchor (48,93); tool icons are centred.
"""
from pathlib import Path
from random import Random
from PIL import Image, ImageDraw, ImageFilter

out = Path(__file__).resolve().parents[1] / 'assets'
rng = Random(470)

def colors(s): return ['#'+v for v in s.split()]
w = colors('432e36 663d35 915234 b86f3e dc9651 f5bc72 ffdf98')
s = colors('30354b 424961 59637a 77839a 99a4b3 bdc8cc e0e5d6 fff3cf')
f = colors('163e3d 1d5342 246949 34844c 549c43 7db742 aed446 d4e964 f4f595')
g = colors('753e34 ac5d28 d88c28 f6b934 ffdf5e fff4a3 fffbe2')
r = colors('582937 87343b ad4034 cf5838 ee7938 ffa65a ffda93')
a = colors('172d42 21506b 247780 39a8a3 6accca a0e4da f7fff2')

def start():
    global img,d
    n=sheet.height
    img = Image.new('RGBA',(n,n)); d = ImageDraw.Draw(img)

def finish(i,ink=w[0]):
    outline=Image.new('RGBA',img.size,ink)
    outline.putalpha(img.getchannel('A').filter(ImageFilter.MaxFilter(3)))
    outline.alpha_composite(img)
    n=img.width
    x,y,x1,y1=outline.getbbox()
    assert 0 < x and 0 < y and x1 < n and y1 < n,(i,outline.getbbox())
    if n==96: assert y1==94
    if n==96 and i in (2,3): assert (x,y,x1,y1)==(23,44,73,94)
    sheet.alpha_composite(outline,(n*i,0))
    print(i,outline.getbbox())

def box(c,x,y,u,v): d.rectangle((x,y,u,v),c)
def line(c,*pts,t=1): d.line(pts,c,t)
def poly(c,*pts): d.polygon(pts,c)
def ellipse(c,x,y,u,v): d.ellipse((x-u,y-v,x+u,y+v),c)
def dot(c,x,y): d.point((x,y),c)

def board(x,y,u,v,t=3):
    """Edge bevels, hand-cut plank grain and occasional knots."""
    box(w[1],x,y,u,v); box(w[t],x,y,u,v-1); line(w[t+1],x,y,u,y)
    for _ in range((u-x)//5):
        x0=rng.randint(x,u-3); yy=rng.randint(y+1,v-1)
        line(w[rng.choice([t-1,t+1])],x0,yy,min(u,x0+rng.randint(1,6)),yy)
    if u-x>21 and v-y>4:
        xx=rng.randint(x+4,u-4); yy=y+3
        line(w[t+1],xx-3,yy,xx,yy+1,xx+2,yy); line(w[t-1],xx-1,yy,xx+1,yy)

def post(x,y,h,width=6):
    box(w[0],x,y,x+width-1,y+h-1);box(w[2],x+1,y+1,x+width-2,y+h-2)
    line(w[4],x+1,y+1,x+1,y+h-3); line(w[3],x+2,y+2,x+2,y+h//2)
    line(w[5],x+1,y+1,x+width-2,y+1)

def rivet(x,y):
    line(w[1],x,y,x,y+1);dot(s[6],x,y)

def flower(x,y,t):
    ellipse(t[1],x,y,3,2);ellipse(t[2],x,y-1,2,2);line(t[3],x-1,y-2,x,y-2)
    dot(g[4],x,y)

def foliage(x,y,width,h):
    ellipse(f[1],x,y,width,h)
    for _ in range(width*2):
        xx=x+rng.randint(-width,width); yy=y+rng.randint(-h,1)
        k=rng.randint(2,4);ellipse(f[k],xx,yy,2,2);line(f[k+2],xx-1,yy-1,xx+1,yy-1)

def lantern(x,y):
    # Warm glass with a brass cap and a faceted foot.
    box(w[0],x-5,y+3,x+5,y+15);box(g[1],x-4,y+4,x+4,y+14)
    box(g[3],x-3,y+5,x+3,y+13);box(g[5],x-2,y+5,x+1,y+12)
    line(g[6],x-2,y+6,x-2,y+10); line(g[2],x+2,y+5,x+2,y+13)
    poly(a[0],x-7,y+4,x-2,y,x+2,y,x+7,y+4)
    poly(a[3],x-5,y+3,x-1,y+1,x,y+1,x+1,y+3)
    line(a[4],x-5,y+3,x-1,y+1);box(a[0],x-6,y+15,x+6,y+16)
    line(a[3],x-5,y+15,x+2,y+15);box(w[1],x-2,y+17,x+2,y+18)

sheet=Image.new('RGBA',(960,96))
# 0: Joiner's table, pegboard, rolled plans, nails and hammer.
start()
for x in [23,63]: post(x,49,44,8)
board(24,80,70,85,2);board(23,75,70,80)
for i in range(3):board(26,48+i*6,66,53+i*6,2)
for x in (26,62):
    post(x,46,20,5);rivet(x+2,50)
for x in [34,43,53]:line(w[1],x,53,x,64,t=3)
box(s[2],33,48,36,55);line(s[5],33,48,33,54);box(w[5],34,55,35,61)
box(s[1],39,50,47,54);box(s[4],39,50,46,52);line(s[6],40,50,44,50);line(w[4],43,54,43,61,t=2)
poly(s[5],50,56,52,50,60,50,57,60,54,62);line(s[2],53,50,60,50,t=2)
for x in (53,55,57):dot(s[2],x,57)
board(19,63,75,69,4);board(18,69,76,74,3)
for x in (23,71):rivet(x,71)
poly(w[6],30,63,48,63,51,68,27,68);line(w[3],33,66,37,64,40,66,44,65)
box(a[1],59,61,67,67);box(a[3],60,62,64,66);box(a[5],60,62,66,62)
for x in (27,67):box(s[1],x-5,87,x+3,89);line(s[4],x-4,87,x,87)
finish(0)

# 1: Cottage, warm tiled gable, ridge chimney and flower boxes.
start()
box(w[1],13,42,83,88)
for i in range(6):board(14,49+i*6,82,54+i*6,3 if i<2 else 4)
for x in (13,35,57,78): post(x,46,42,6)
for j in range(2):
    for x in range(12,82,10):
        y=82+j*4;k=rng.choice([2,3,4]);box(s[1],x,y,x+9,y+4);box(s[k],x+1,y+1,x+9,y+3);line(s[k+1],x+1,y+1,x+6,y+1)
for x in (20,63):
    box(w[1],x-1,58,x+13,74);box(w[5],x,59,x+12,72);box(a[1],x+1,60,x+11,71)
    poly(a[3],x+1,63,x+10,60,x+11,66,x+2,71);poly(a[4],x+1,65,x+6,60,x+8,60,x+1,68)
    line(a[5],x+6,70,x+11,65);line(w[2],x+6,60,x+6,71);line(w[1],x+1,65,x+11,65)
    board(x-2,73,x+14,77,2);foliage(x+6,72,6,2)
    for xx,yy in [(1,70),(7,71),(12,69)]:flower(x+xx,yy,r)
# Arched oak door and brass porthole.
ellipse(w[0],48,64,10,10);box(w[0],38,64,58,87)
ellipse(a[1],48,64,8,8);box(a[1],40,64,56,86)
for x in [41,45,49,53]:
    box(a[2],x,63,x+2,83);line(a[3],x,65,x,80)
ellipse(w[0],48,64,5,5);ellipse(g[3],48,64,4,4);ellipse(a[1],48,64,3,3);line(a[5],46,65,49,62)
ellipse(w[1],53,76,2,2);ellipse(g[4],53,75,1,1)
board(37,85,59,88);board(34,89,62,92,4)
# Shingle rows on the broad roof plane.
poly(w[0],6,52,20,18,75,18,89,52,88,56,6,56)
for j in range(6):
    lo=19-2*j; hi=76+2*j; y=18+j*6
    for xx in range(lo,hi+1,8):
        u=min(hi,xx+7);k=rng.choice([2,3,3,4])
        poly(r[1],xx,y,u,y,u+1,y+6,u,y+8,xx,y+8,xx-2,y+6)
        poly(r[k],xx,y,u,y,u,y+5,u-1,y+6,xx,y+6,xx-1,y+4)
        line(r[k+1],xx,y+1,xx-1,y+4,xx,y+5);line(r[k+1],xx+2,y+1,xx+2,y+3)
line(w[1],6,55,88,55,t=3);line(w[4],6,54,88,54)
board(17,15,78,19,3)
for y in [10,14,18,22]:
    box(s[1],63,y,73,y+3);box(s[3],64,y,69,y+2);box(s[2],70,y,72,y+2);line(s[5],64,y,67,y)
box(s[1],61,7,75,11);box(s[4],61,7,73,9);line(s[6],61,7,73,7);line(s[2],65,8,71,8)
# Projecting cross gable, carved trims, attic vent.
poly(w[1],23,55,48,26,73,55);poly(w[3],28,55,48,33,68,55)
for y in range(40,56,4):
    n=y-36;line(w[2],48-n,y,48+n,y);line(w[4],48-n,y+1,48+n,y+1)
for k,dy,t in [(0,1,7),(2,0,5),(5,-1,3),(6,-2,1)]:line(w[k],22,56+dy,48,26+dy,74,56+dy,t=t)
ellipse(w[1],48,46,6,6);ellipse(w[5],48,46,5,5);ellipse(a[1],48,46,4,4)
line(a[4],45,46,48,43);line(w[4],44,46,52,46);line(w[4],48,42,48,50)
for x in (13,76):
    foliage(x,85,5,3);flower(x-2,83,r);flower(x+3,85,g)
finish(1)

# 2/3: 50x50 boardwalks; keep the two lateral edges flush between tiles.
for idx in (2,3):
    start()
    box(w[1],24,45,71,92)
    for i in range(8):
        x=24+i*6; k=rng.choice([3,4,4]);box(w[k],x,47,x+4,88)
        line(w[k+1],x,47,x,87);line(w[k+1],x,47,x+4,47)
        for _ in range(6):
            yy=rng.randint(50,82);xx=rng.randint(x+1,x+4)
            line(w[rng.choice([k-1,k+1])],xx,yy,xx,yy+rng.randint(1,5))
        for yy in (53,83):rivet(x+2,yy)
    board(24,88,71,92,2);board(24,46,71,49,3)
    if idx==3:
        for y in (48,86):
            line(w[1],24,y+2,71,y+2,t=2)
            board(24,y-2,71,y+1,3)
            for x in (27,67):rivet(x,y)
    else:
        for y in (48,85):
            for x in (28,67):
                box(w[1],x-4,y,x+4,y+5);box(w[3],x-3,y,x+1,y+5)
                ellipse(w[1],x,y,4,3);ellipse(w[5],x,y,3,2);ellipse(w[3],x,y,1,1);line(w[6],x-2,y-1,x,y-1)
        for i in range(3):
            d.ellipse((32+i,53+i,43-i,63-i),outline=w[6-i]);dot(w[2],34+i,55+i)
        line(w[6],42,59,45,62,45,66,48,67)
    finish(idx)

# 4/7: The same furrows, in two different stages of growth.
for idx in [4,7]:
    start();soil=Random(34)
    box(w[1],24,51,71,92);box(w[2],24,50,71,89)
    for j in range(4):
        y=51+j*10;board(24,y,71,y+8,3)
        for i in range(42):
            x=soil.randint(25,70);v=soil.randint(y+1,y+7);line(w[soil.choice([2,2,3,4])],x-1,v,x,v)
        for i in range(5):
            x=29+i*9;v=y+5+soil.randint(-1,1);ellipse(w[1],x,v,3,1)
            line(f[1],x,v,x,v-7,t=2);line(f[6],x,v-1,x,v-6)
            for side in (-1,1):
                xx=x+side*4;yy=v-6+side
                poly(f[2],x,v-2,xx,yy+2,xx,yy,x+side*2,yy,x,v-4)
                line(f[5],x,v-3,xx,yy);dot(f[7],xx,yy)
            if idx==7:
                for dx in (-2,1):
                    tx=x+dx;ty=v-rng.randint(13,18);line(g[3],x,v-1,tx,ty,t=2)
                    for q in range(4):
                        side=(-1)**q;line(g[1],tx,ty+q*2+2,tx+side*2,ty+q*2,t=2)
                        line(g[4],tx,ty+q*2+1,tx+side*2,ty+q*2-1)
                    line(g[5],tx,ty+2,tx,ty-2)
    finish(idx)

# 5: Split-rail fence.
start()
for y in (70,80):board(24,y,71,y+5,3)
for x in (27,44,61):
    post(x,65,28,8);poly(w[4],x,65,x+3,62,x+7,65);line(w[6],x,65,x+3,62,x+5,63)
    for y in (72,82):rivet(x+3,y)
finish(5)

# 6: Glazed flowerpot.
start()
poly(r[1],35,77,60,77,57,92,39,92);poly(r[3],36,77,56,77,54,91,40,91)
poly(r[4],38,77,47,77,46,90,41,90);line(r[5],39,80,41,88)
box(r[1],33,73,62,79);box(r[4],34,74,59,77);line(r[6],35,74,52,74)
line(w[6],39,82,43,85,47,82,51,85,55,82);foliage(47,72,13,6)
for x,y,c in [(38,67,r),(42,61,g),(50,58,r),(56,64,g),(47,69,g),(60,70,r),(52,67,r),(42,71,r)]:flower(x,y,c)
finish(6)

# 8: Reinforced treasure chest.
start()
box(w[1],29,73,66,92);box(w[2],31,69,64,76)
for j in range(4):board(30,72+j*5,65,76+j*5,3-j//2)
board(32,68,63,72,4)
for x in (32,59):
    box(g[0],x,68,x+4,91);box(g[3],x+1,68,x+3,90);line(g[5],x+1,69,x+1,89)
    rivet(x+2,75);rivet(x+2,87)
box(w[0],29,79,66,80);box(g[2],29,78,66,78)
box(w[0],43,76,52,85);box(g[3],44,77,51,84);line(g[5],44,77,50,77)
ellipse(w[0],47,80,1,1);line(w[0],47,80,47,82)
finish(8)

# 9: Bronze hanging lantern.
start();post(40,37,55,7);line(w[1],42,54,57,39,t=4);line(w[4],42,53,57,38,t=2)
board(37,35,63,40,3);rivet(43,37);line(s[1],58,41,58,46,t=2);lantern(58,46)
for y in (43,77,83):box(a[1],39,y,47,y+3);line(a[4],40,y,44,y)
box(s[1],37,87,49,92);box(s[3],38,87,46,91);line(s[5],38,87,45,87);finish(9)
sheet.save(out/'buildings.png')

# Inventory icons, each on its own 32px canvas.
sheet=Image.new('RGBA',(256,32))
for i in (0,1,2):
    start()
    line(w[1],6,26,24,8,t=5);line(w[3],5,26,24,7,t=3);line(w[5],5,25,24,6)
    for x in (6,9,12):line(w[1],x-1,30-x,x+2,33-x)
    if i==0:
        poly(s[1],11,6,15,4,21,8,27,14,28,20,23,23,15,15,17,11)
        poly(s[3],11,6,15,4,22,9,27,14,25,19,17,14,18,10)
        poly(s[5],18,14,22,13,26,10,28,16,28,20,24,23,18,17)
        line(s[7],18,17,24,23,28,20,t=2);line(s[6],12,6,15,5,20,8)
    elif i==1:
        poly(s[1],7,4,14,3,21,6,27,12,29,19,28,25,24,17,18,11,12,7)
        poly(s[4],7,4,14,3,21,6,27,12,29,19,28,22,25,14,19,9,13,6)
        line(s[7],8,4,14,3,21,6,27,12);line(s[2],17,10,21,6,t=3)
    else:
        poly(s[1],13,10,21,4,28,3,28,11,22,19)
        poly(s[4],14,10,21,5,27,4,26,11,21,17)
        poly(s[6],16,9,21,5,27,4,19,12);line(s[2],15,16,22,9,t=3);line(s[5],14,15,21,8)
        d.polygon([(3,22),(9,22),(9,28),(3,28)],outline=w[4],width=2)
    finish(i,s[0])
start();line(a[5],26,6,26,20);line(s[4],26,21,26,26,23,28,21,26)
line(w[2],4,27,12,11,20,5,26,5,t=3);line(w[5],4,26,11,12,20,5,26,5)
line(w[1],4,27,8,20,t=4);ellipse(a[1],11,20,4,4);ellipse(a[3],11,20,3,3);ellipse(g[4],11,20,1,1)
ellipse(r[4],26,17,2,4);box(s[7],24,17,28,19);finish(3)
start();poly(a[2],3,10,12,15,19,7,21,12,28,16,22,22,17,26,16,21,12,19,3,24,5,17)
ellipse(a[2],18,16,10,6);ellipse(a[3],18,16,9,5);ellipse(a[5],18,18,8,3)
line(a[6],11,15,16,12,22,12);line(a[1],18,16,19,19,22,20)
ellipse(a[6],24,15,2,2);ellipse(a[0],24,15,1,1);line(a[4],4,12,8,16,4,22);finish(4,a[0])
start()
for x,y in [(12,6),(21,4),(25,12)]:
    line(g[1],6,28,x,y,t=3);line(g[4],6,27,x,y)
    for k in range(5):
        tx=x-k;ty=y+k*2;dx=(-1)**k*3
        line(g[2],tx,ty+2,tx+dx,ty-1,t=3);line(g[4],tx,ty+1,tx+dx,ty-2,t=2);dot(g[5],tx+dx,ty-2)
finish(5)
start();box(w[2],12,4,19,9);box(w[5],13,4,18,5);box(a[1],5,14,26,24)
d.rounded_rectangle((7,7,24,27),4,a[2]);box(a[3],8,12,20,24);box(w[1],9,18,22,26);box(w[3],10,19,21,25)
d.rounded_rectangle((6,6,25,16),4,w[2]);d.rounded_rectangle((6,6,24,14),3,w[4]);line(w[6],8,8,21,8)
for x in (10,19):box(w[1],x,7,x+2,18);box(g[4],x,13,x+2,15)
line(w[5],11,20,20,20);finish(6)
start();ellipse(g[1],16,17,11,11);ellipse(g[3],15,15,11,11);ellipse(g[5],15,14,10,10);ellipse(g[2],15,15,9,9);ellipse(g[3],16,16,8,8)
poly(g[1],16,8,18,13,23,15,18,18,16,23,13,18,8,15,13,13);poly(g[5],15,8,17,13,22,15,17,17,15,21,13,17,9,15,13,13)
line(g[6],6,11,11,6,16,5);finish(7,g[0]);sheet.save(out/'tools.png')
