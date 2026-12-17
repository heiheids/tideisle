"""Original 1:1 pixel art for Tideisle. Run with Python + Pillow, no input files."""
from pathlib import Path
from random import Random
from PIL import Image, ImageDraw, ImageFilter

rng = Random(4417)
sheet = Image.new('RGBA',(512,80))

def palette(s): return ['#'+c for c in s.split()]
wood=palette('432e36 663d35 915234 b86f3e dc9651 f5bc72 ffdf98')
rock=palette('30354b 424961 59637a 77839a 99a4b3 bdc8cc e0e5d6 fff3cf')
fir=palette('16343b 164443 1c5950 22705b 328961 52a963 7bc864 b2df70 dff28d')
leaf=palette('163e3d 1d5342 246949 34844c 549c43 7db742 aed446 d4e964 f4f595')

def start():
    global im,d
    im=Image.new('RGBA',(64,80)); d=ImageDraw.Draw(im)

def finish(i,col):
    # Orthogonal one-pixel outline keeps diagonals light.
    mask=im.getchannel('A').filter(ImageFilter.MaxFilter(3))
    line=Image.new('RGBA',im.size,col); line.putalpha(mask); line.alpha_composite(im)
    box=line.getbbox(); assert box[0]>0 and box[2]<64 and box[1]>0 and box[3]==78,box
    sheet.alpha_composite(line,(i*64,0))

def poly(c,*pts): d.polygon(pts,c)
def stroke(c,*pts): d.line(pts,c)
def dot(c,x,y): d.point((x,y),c)
def oval(c,x,y,w,h): d.ellipse((x-w,y-h,x+w,y+h),c)
def rect(c,x,y,w,h): d.rectangle((x,y,x+w-1,y+h-1),c)

def trunk():
    a=wood
    poly(a[1],19,74,26,69,29,62,27,40,37,41,36,65,39,70,45,74,40,74,35,73,34,76,30,76,28,73,24,75)
    poly(a[2],20,74,28,67,30,57,34,58,33,68,32,75,29,71,23,74)
    poly(a[3],22,73,28,67,29,61,31,61,30,68,28,70)
    stroke(a[4],24,72,28,69,29,66); stroke(a[3],30,71,31,73,32,75)
    stroke(a[2],36,67,37,71,43,74);stroke(a[0],34,66,34,71,35,72)
    stroke(a[1],31,70,32,65,32,62);stroke(a[3],34,70,33,73)

# Conifer: each skirt has a crest, underfold, broken edge and lit sprays.
start();trunk()
for k,(x,y,w,h) in enumerate([(32,36,25,29),(31,29,22,26),(33,22,19,24),(31,15,15,21),(32,8,10,19)]):
    def pt(u,v): return round(x+w*u),round(y+h*v)
    def shape(n,uv): d.polygon([pt(u,v) for u,v in uv],fir[n])
    shape(1,[(0,0),(-.47,.35),(-.71,.55),(-.55,.53),(-1,.8),(-.78,.78),(-.87,.88),(-.53,.82),(-.64,.94),(-.39,.89),(-.25,.84),(-.3,.97),(-.08,.92),(.02,1.05),(.31,.88),(.28,.99),(.53,.9),(.66,.82),(.72,.93),(.83,.83),(.8,.75),(1,.79),(.69,.54),(.8,.54),(.42,.29)])
    shape(2,[(0,0),(-.7,.5),(-.57,.5),(-1,.77),(-.56,.66),(-.67,.81),(-.42,.75),(-.45,.84),(-.2,.73),(-.2,.9),(.05,.8),(.05,.99),(.24,.8),(.39,.85),(.52,.72),(.7,.83),(.69,.67),(.92,.75),(.67,.51),(.46,.41)])
    shape(3,[(0,0),(-.7,.5),(-.61,.47),(-.98,.75),(-.68,.68),(-.53,.58),(-.65,.73),(-.35,.63),(-.36,.76),(-.14,.63),(-.12,.81),(.07,.66),(.17,.83),(.26,.68),(.43,.76),(.37,.59),(.57,.64),(.49,.53),(.79,.61),(.4,.31)])
    shape(4,[(0,0),(-.6,.44),(-.54,.45),(-.92,.72),(-.65,.62),(-.39,.48),(-.56,.66),(-.29,.54),(-.31,.66),(-.08,.49),(-.09,.69),(.11,.57),(.16,.7),(.21,.49),(.43,.54),(.21,.27)])
    for u,v,t in [(-.65,.5,5),(-.38,.55,5),(-.15,.55,5),(.06,.61,4),(.31,.57,3),(.57,.57,3),(-.35,.3,5),(-.14,.28,6),(.02,.25,4)]:
        xx,yy=pt(u,v); yy+=rng.randint(-1,1); s=-1 if u<0 else 1
        for j in range(3):
            a=xx+s*(j-1)*2;b=yy+rng.randint(-1,2); r=rng.randint(2,4)
            stroke(fir[t],a,b,a+s,b+2,a+s*r,b+r);stroke(fir[t],a+s,b+1,a+s*r,b+r-1)
            if j!=2:stroke(fir[t+1],a,b,a+s,b+1)
    if k==4:
        poly(fir[5],32,7,31,11,27,16,30,15,28,19,32,15,33,17,33,13)
        stroke(fir[7],32,8,31,12,29,14);stroke(fir[6],31,14,30,16)
finish(0,fir[0])

# Round canopies are grouped into irregular sunlit boughs.
def crown(x,y,w,h,t,p=leaf):
    def cluster(cx,cy,rx,ry,c):
        oval(c,cx,cy,rx,ry)
        for u,v in [(-.9,0),(-.7,-.5),(-.4,-.8),(.1,-.84),(.63,-.56),(.82,-.18),(.75,.36),(.36,.74),(-.28,.74),(-.7,.54)]:
            oval(c,cx+round(u*rx),cy+round(v*ry),max(1,rx//4+rng.randint(0,1)),max(1,ry//4))
    cluster(x,y,w,h,p[t]);cluster(x-1,y-h//5,w-1,h*3//4,p[t+1]);cluster(x-w//5,y-h//3,w*2//3,h//2,p[t+2])
    for j in range(w+3):
        xx=x+rng.randint(-w+1,w-1); yy=y+rng.randint(-h*2//3,h*2//3)
        if ((xx-x)/w)**2+((yy-y)/h)**2>1:continue
        n=t+(3 if yy<y and xx<x+w//3 else 1 if yy>y+h//3 else 2)
        s=rng.choice([-1,1]);stroke(p[n],xx,yy,xx+s,yy,xx+2*s,yy-1);dot(p[n],xx+s,yy-1)
        if rng.random()<.52: stroke(p[n],xx-s,yy+1,xx-s*2,yy)
        if n==t+3:dot(p[n+1],xx,yy-1)

start();trunk()
poly(wood[1],30,65,18,50,20,46,30,56,37,57,49,46,48,52,35,66)
poly(wood[3],29,62,20,50,26,54,30,59,32,60,34,62,32,68,32,61)
stroke(wood[2],35,61,41,56,45,54);stroke(wood[4],27,59,29,61,29,65)
for row in [(30,37,20,19,0),(18,43,10,10,1),(46,43,11,11,1),(29,47,11,10,1),(45,31,12,12,2),(18,33,12,12,2),(32,31,14,14,2),(39,39,11,9,2),(22,39,10,9,3),(42,25,10,10,3),(22,23,10,10,3),(32,20,12,11,4),(30,32,8,7,3)]:crown(*row)
# Break up the crown's edge with paired leaves and a few small foreground tufts.
for x,y,n in [(6,32,5),(10,23,5),(16,14,6),(25,11,7),(36,9,6),(46,18,5),(54,25,4),(57,38,3),(50,48,3),(33,54,3),(16,51,3),(8,44,4),(18,35,6),(24,26,7),(42,31,6),(33,44,5),(38,21,7),(22,44,5),(48,40,4)]:
    stroke(leaf[n-1],x-2,y-2,x,y,x+3,y-3);stroke(leaf[n],x-3,y-2,x-1,y-2,x,y-1);stroke(leaf[n+1],x+1,y-2,x+2,y-3,x+3,y-3)
finish(1,leaf[0])

start();oval(leaf[0],32,70,16,6)
for row in [(25,68,9,6,1),(42,67,8,7,1),(35,70,8,5,1),(34,61,9,7,2),(22,64,6,6,3),(41,64,6,5,2),(30,60,7,6,3),(30,68,6,4,2)]:crown(*row)
for x,y in [(23,62),(26,64),(31,57),(34,59),(39,64),(42,63),(30,68),(28,71),(45,69),(19,68)]:
    oval('#672e43',x,y,2,2);rect('#e8354f',x-1,y-1,3,3);dot('#ffb776',x-1,y-1);dot('#ff6552',x,y-1)
finish(2,leaf[0])

# Faceted granite, cool shade and bright chipped rims.
def stone(x,y,w,h,t=0):
    def sh(n,*uv):d.polygon([(round(x+w*a/10),round(y+h*b/10)) for a,b in zip(uv[::2],uv[1::2])],rock[n+t])
    sh(0,-10,-1,-9,-5,-4,-9,3,-10,8,-7,10,-2,8,0,-5,0)
    sh(2,-9,-2,-8,-5,-4,-9,3,-10,8,-7,9,-3,5,-1,-5,-1)
    sh(3,-9,-2,-8,-5,-4,-9,3,-10,4,-7,1,-5,-2,-1,-6,-1)
    sh(4,-8,-4,-4,-9,3,-10,7,-7,2,-5,-3,-5)
    sh(5,-8,-5,-4,-9,3,-10,1,-8,-3,-8)
    sh(1,3,-4,7,-6,6,-4,8,-2,4,-1,0,-1)
start();stone(39,71,13,18);stone(27,74,14,22,1);stone(43,75,9,10);stone(30,76,7,8);stone(15,74,5,5,1);stone(52,76,3,3);stone(19,76,2,2)
stroke(rock[1],34,55,31,58,30,62,26,64,25,67);stroke(rock[5],31,60,32,59,34,59);stroke(rock[6],23,61,26,61);dot(rock[6],21,63)
finish(3,'#303448')

start();a=wood
poly(a[1],11,72,19,68,23,67,24,64,16,59,17,57,24,59,29,65,38,62,43,56,45,57,44,61,52,59,54,63,48,68,37,70,32,74,25,76,19,74,12,76)
poly(a[3],11,72,22,68,28,68,40,63,51,60,52,63,42,66,33,68,28,72,21,71,13,74)
stroke(a[5],12,72,22,69,27,69,35,65,50,61);stroke(a[2],23,73,27,74,38,68,46,67);stroke(a[4],25,74,29,72,33,71)
poly(a[3],17,58,24,60,29,66,26,68,24,63);stroke(a[5],18,58,24,61,26,64);stroke(a[4],40,62,44,57)
oval(a[1],15,72,4,4);oval(a[5],15,72,3,3);oval(a[3],15,72,2,2);dot(a[6],14,71);dot(a[1],15,72)
stroke(a[1],30,68,36,66,39,66);stroke(a[6],42,63,45,62)
finish(4,a[0])

start();s=palette('996040 bf8149 e0a759 f6c976 ffe29a fff1bd fffadc')
poly(s[1],12,74,17,70,22,69,26,64,30,62,35,62,41,67,44,68,49,69,52,73,44,74,35,76,22,75)
poly(s[2],13,74,18,70,23,69,27,64,34,62,39,67,40,70,47,70,49,72,36,75,25,74)
poly(s[3],15,73,22,70,28,64,34,62,38,68,39,71,44,72,34,74)
poly(s[4],18,72,24,69,27,65,31,62,35,63,31,66,34,67,26,69,29,70)
stroke(s[5],25,68,29,64,34,63)
for j in range(40):
    x=rng.randrange(13,51);y=rng.randrange(64,76)
    if im.getpixel((x,y))[3]:dot(rng.choice(s[1:6]),x,y)
for x,y in [(11,75),(19,76),(49,75),(54,72)]:rect(s[3],x,y,2,1)
poly('#a45749',33,71,34,67,36,65,40,65,43,68,42,71,37,74)
poly('#f78e68',34,70,35,67,38,65,41,66,42,70,37,73)
for x,y in [(34,69),(36,66),(39,66),(42,68)]:stroke('#ffedc0',x,y,37,72)
finish(5,'#a76e48')

start();rect(a[1],29,47,6,30);rect(a[3],30,47,3,29);rect(a[4],30,48,1,27);rect(a[5],29,47,6,1);rect(a[0],29,64,6,3)
poly(a[1],16,51,43,51,50,57,43,64,16,64,16,60,18,59,16,58)
poly(a[3],16,51,43,51,50,57,43,62,16,62,16,60,18,59,16,58)
stroke(a[5],16,51,43,51,49,57);stroke(a[4],17,52,43,52);stroke(a[2],19,60,28,60,34,61,43,61);stroke(a[4],17,54,23,54,29,53);stroke(a[2],17,56,22,56)
poly(a[0],26,56,36,56,36,53,43,57,36,61,36,58,26,58);stroke(a[5],27,59,35,59)
for x in [20,45]:oval(a[1],x,57,1,1);dot(rock[5],x,56)
finish(6,a[0])

start();oval(a[0],32,71,14,4)
for x,y in [(20,70),(25,67),(38,67),(45,70)]:stone(x,y,4,5)
for u,v in [(20,44),(44,20)]:
    poly(a[1],u,75,u,70,v,65,v,70);stroke(a[4],u,70,v,65);stroke(a[2],u,73,v,68);oval(a[0],u,72,3,3);oval(a[4],u,72,2,2);oval(a[2],u,72,1,1)
for x,y in [(25,75),(31,76),(38,75)]:stone(x,y,3,4)
poly('#b73836',25,69,22,64,23,57,26,60,29,55,32,48,36,53,37,59,41,54,42,63,39,69,35,71,29,71)
poly('#ff6525',25,67,23,60,27,63,30,57,32,48,35,54,35,61,40,57,41,63,37,69,30,70)
poly('#ffbe20',26,66,27,61,29,64,33,54,34,61,36,64,39,60,38,66,35,69,29,69)
poly('#fff488',28,68,30,63,31,66,33,60,35,65,36,64,35,69,30,69);stroke('#fffde4',31,68,33,65,34,68)
finish(7,'#532f37');d=ImageDraw.Draw(sheet);rect('#ffab29',7*64+25,51,2,3);dot('#ff6c21',7*64+38,48)
path=Path(__file__).resolve().parents[1]/'assets'/'props.png';path.parent.mkdir(exist_ok=True);sheet.save(path)
