"""花枫捕食者。64px 单元，基线 57，动作行：移动、蓄力、释放、受击。"""
from pathlib import Path
from PIL import Image, ImageDraw
from math import sin, cos, tau
ROOT = Path(__file__).resolve().parents[1]
INK, GOLD, LIGHT = '#25172c', '#ffb347', '#fff1bd'
RED, PINK, ROSE = '#a72e52', '#ff7592', '#ffcbcc'
JADE, TEAL, MOSS = '#205060', '#37847b', '#a6d36d'


def croc(d, row, f):
    # 蓄力后缩，攻击时上颚抬高再猛然合上。尾梢独立摆动。
    dx = ([0,1,1,0,-1,-1], [0,-1,-2,-3,-4,-5], [1,3,4,3,2,1], [-4,-6,-5,-3,-1,0])[row][f]
    gape = ([0]*6, [1,2,4,6,8,10], [12,9,2,0,1,0], [3,2,1,0,1,0])[row][f]
    y = ([42,41,42,43,44,43], [42,43,44,45,45,46], [38,37,40,43,44,43], [40,39,42,45,44,43])[row][f]
    tip = y + [1,-4,-7,-2,4,6][f]
    x = 28 + dx//2
    d.polygon([(2,tip),(12,y-5),(x,y-8),(x,y+6),(13,y+3)], JADE,INK)
    d.line([(3,tip),(14,y-4),(x,y-6)], MOSS,2)
    for k in range(3):
        a=10+k*4
        d.line([(a,y-2-k),(a+2,y+1-k)],TEAL,2)
    for far in [True,False]:
        if not far:
            d.ellipse((x-13,y-9,x+14,y+9), TEAL, INK)
            d.arc((x-12,y-8,x+13,y+8),5,168,MOSS,4)
            # 枫叶状背鳞，暖色轮廓与腹部冷色分开。
            for i in range(6):
                a=x-13+i*5; b=y-5-([0,2,3,3,2,0][i]); h=[5,8,12,10,8,5][i]
                d.polygon([(a-3,b),(a-5,b-h),(a,b-h//2),(a+2,b-h+2),(a+4,b),(a,b+4)], '#cb4532',INK)
                d.line([(a-4,b-h+2),(a,b),(a+3,b-1)],GOLD,1)
                d.point((a,b+5),MOSS)
        for side in [-1,1]:
            t=(f+3*(far==(side==1)))%6
            a=x+side*9+int(far)*3
            u=a+([0,3,4,0,-3,-4][t] if not row else dx//2)
            v=56-3*int(far)-([0,0,1,3,2,0][t] if not row else 0)
            d.polygon([(a-4,y),(a+3,y+1),(u+1,v-4),(u+6,v),(u-3,v),(u-5,v-5)],JADE,INK)
            d.line([(a-3,y+1),(u-3,v-5),(u,v-2)],TEAL,2)
            for j in [0,3]:d.line([(u+j,v-2),(u+j+1,v)],LIGHT)
    a=41+dx
    d.polygon([(a-7,y),(a+16,y),(a+15,y+6),(a+2,y+8),(a-7,y+5)],MOSS,INK)
    d.polygon([(a-2,y),(a+15,y-gape),(a+14,y+3),(a+4,y+4)],RED,INK)
    d.polygon([(a-7,y-5),(a,y-10),(a+5,y-5),(a+14,y-5-gape),(a+17,y-3-gape),(a+16,y-gape),(a+2,y+2),(a-5,y+1)],TEAL,INK)
    d.line([(a+5,y-4),(a+14,y-4-gape)],MOSS,2)
    for i in [5,9,13]:
        b=y+1-round(gape*i/16)
        d.polygon([(a+i,b),(a+i+2,b),(a+i+1,b+3)],LIGHT)
    d.ellipse((a-4,y-10,a+2,y-4),INK);d.rectangle((a-2,y-8,a,y-6),GOLD);d.point((a-1,y-7),INK)
    d.point((a+14,y-3-gape),INK)


def crab(d,row,f):
    # 正面横行：错开三对足的落点，钳尖蓄力举高，合钳后回收。
    y=([39,38,39,40,39,38],[39,39,40,41,42,43],[34,35,38,42,41,40],[42,44,43,41,40,39])[row][f]
    lift=([0,2,3,1,-1,-2],[2,5,8,11,14,17],[9,4,-2,-5,-2,0],[-2,-5,-3,0,1,0])[row][f]
    gap=([3]*6,[3,4,5,6,7,8],[7,4,1,0,1,2],[1,0,1,2,2,3])[row][f]
    x=32+([0,1,1,0,-1,-1] if not row else [0,-1,-2,-1,0,1])[f]
    for s in [-1,1]:
        for j in range(3):
            t=(f+j*2+3*(s<0))%6
            a=x+s*(22-j*5);u=a+s*1+([0,2,3,0,-2,-3][t] if not row else 0)
            v=53+j*2-([0,2,3,1,0,0][t] if not row else 0)
            path=[(x+s*6,y+4),(a,y+j*3),(u,v)]
            for c,w in [(INK,6),(RED,4),(PINK,2)]:d.line(path,c,w)
    d.ellipse((x-16,y-13,x+16,y+11),RED,INK)
    d.ellipse((x-14,y-13,x+14,y+4),PINK,INK)
    for k in range(5):
        a=x+round(cos(tau*k/5-1.57)*6);b=y-6+round(sin(tau*k/5-1.57)*5)
        d.ellipse((a-4,b-3,a+4,b+3),ROSE,RED)
    d.ellipse((x-3,y-9,x+3,y-3),GOLD,RED);d.point((x,y-6),LIGHT)
    d.arc((x-4,y+2,x+4,y+7),15,165,LIGHT,1)
    for s in [-1,1]:
        a=x+8*s
        d.ellipse((a-3,y-1,a+3,y+6),INK);d.rectangle((a-1,y,a+1,y+2),LIGHT)
        a=x+s*(20 if row!=2 else 17); b=y-5-lift+s
        d.line([(x+12*s,y+6),(a,y+1),(a,b)],INK,7);d.line([(x+12*s,y+6),(a,y+1),(a,b)],RED,4)
        d.ellipse((a-7,b-5,a+7,b+7),RED,INK)
        d.polygon([(a-6*s,b+2),(a-8*s,b-gap-4),(a-3*s,b-gap-1),(a,b+1)],PINK,INK)
        d.polygon([(a,b),(a+2*s,b-7),(a+7*s,b-11),(a+8*s,b),(a+3*s,b+5)],PINK,INK)
        d.line([(a+6*s,b-8),(a+4*s,b-4),(a+4*s,b)],ROSE,2)


def build():
    frames=[Image.new('RGB',(144,64),'#312038') for _ in range(24)]
    for n,(paint,name) in enumerate([(croc,'maple_croc'),(crab,'bloom_crab')]):
        sheet=Image.new('RGBA',(384,256))
        for i,canvas in enumerate(frames):
            tile=Image.new('RGBA',(64,64));paint(ImageDraw.Draw(tile),i//6,i%6)
            sheet.paste(tile,(i%6*64,i//6*64));canvas.paste(tile,(4+n*72,0),tile)
        sheet.save(ROOT/'assets'/f'{name}.png')
    frames=[p.resize((576,256),Image.Resampling.NEAREST) for p in frames]
    (ROOT/'target').mkdir(exist_ok=True)
    frames[0].save(ROOT/'target/grove87.gif',save_all=True,append_images=frames[1:],loop=0,duration=[120]*6+[150]*6+[70]*12)

if __name__=='__main__':build()
