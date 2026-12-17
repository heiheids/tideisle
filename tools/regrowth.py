"""树木再生图集。64×80，地面锚点 (32, 76)。从上到下：伐桩、萌芽、幼树。"""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter
from math import sin, cos

BARK=['542e2a 995032 ce8040 ffce78','6f392c b16238 e38f43 ffe39a','46252e 873535 bf5534 ffa061','2c1f39 57304b 98403d ff8856','332839 594050 8a6456 f9bd80']
LEAVES=['103b37 186049 269462 54c974 bce971','314737 598038 96b941 d6d859 ffe695','09383c 105b4a 118962 38c16b b4eb74','461e40 872044 ce4435 ff782f ffda56','133355 215877 358395 75c4cb e0ffff']
INK='#101a30'

def make(b,s):
    im=Image.new('RGBA',(64,80));d=ImageDraw.Draw(im)
    wood=['#'+i for i in BARK[b].split()];c=['#'+i for i in LEAVES[b].split()]
    def ellipse(x,y,w,h,color,edge=None):d.ellipse((x-w,y-h,x+w,y+h),color,edge)
    def branch(points,width):
        for size,color in [(width+2,INK),(width,wood[0]),(width-2,wood[1])]:d.line(points,color,size,joint='curve')
        d.line([(x-1,y-1) for x,y in points],wood[2],1)
    def blade(x,y,angle,length,width):
        def xy(i,j):return round(x+i*sin(angle)+j*cos(angle)),round(y-i*cos(angle)+j*sin(angle))
        end=xy(length,0);l=xy(length*.54,-width);r=xy(length*.63,width)
        d.polygon([(x,y),l,end,r],c[1],c[0]);d.polygon([(x,y),l,end],c[3]);d.line([l,end],c[4]);d.line([(x,y),xy(length*.67,0)],c[2])
    # 向外的支撑根在红树林中更长，树桩切口单独绘制年轮。
    for i in [-2,-1,1,2]:
        branch([(32,54 if b==2 else 63),(32+i*6,63 if b==2 else 69),(32+i*(13 if b==2 else 10),74-abs(i))],5)
    if s==0:
        d.polygon([(20,55),(44,55),(45,67),(37,73),(27,73),(19,67)],wood[0],INK)
        for x in range(21,44,5):
            h=71-abs(x-32)//3;d.line((x,56,x-1,h),wood[1],3);d.line((x-1,60,x-2,h-3),wood[2],1)
        for i in range(3):ellipse(32,55,13-i*4,6-i*2,wood[3],INK if i==0 else wood[1])
        d.line([(40,59),(36,57),(38,57),(36,55)],wood[0]);
        for x,y in [(11,67),(47,73),(53,64)]:d.polygon([(x,y),(x+5,y-3),(x+4,y)],wood[3],wood[1])
    elif s==1:
        branch([(32,71),(30,60),(33,49)],5)
        for x,y,a in [(32,64,-1.3),(31,60,.93),(31,55,-.78),(32,50,.36)]:blade(x,y,a,16,5)
    else:
        branch([(32,71),(30,54),(34,37),(32,21)],9)
        if b==0 and s==3:
            # 玩家栽种成熟后是阔叶树，幼树不能沿用松树轮廓。
            for x,y,r in [(22,37,15),(43,36,14),(29,22,16),(35,39,14),(40,23,11)]:
                ellipse(x,y,r,r-2,c[0]);ellipse(x-1,y-3,r-1,r-4,c[1]);ellipse(x-3,y-5,r-4,r-6,c[2])
                for i in range(4):
                    px=x-8+(i*7)%14;py=y-8+i*3
                    d.line((px,py,px+3,py-2,px+5,py),c[3 if i else 4],2)
        elif b in (0,4):
            for i in range(4):
                y=36-i*7;w=25-i*5
                for j in range(-3,4):
                    x=32+j*w//3;h=y+14-abs(j)*2
                    d.polygon([(32,y-12),(x-5,h-3),(x,h),(x+4,h-5)],c[0]);d.polygon([(32,y-12),(x-5,h-6),(x,h-3),(x+3,h-9)],c[1+i%2]);d.line((x-3,h-8,x,h-6),c[3 if b==0 else 4],2)
            blade(32,21,0,16,5)
        elif b==1:
            for y in range(42,69,5):d.line((27,y,34,y+2),wood[3])
            for i in range(-4,5):
                a=i*.51;length=19+2*abs(i)
                for k in range(2,10):
                    x=round(33+sin(a)*length*k/10);y=round(27-cos(a)*length*k/10+(k/4)**2)
                    blade(x,y,a+(0.8 if i>=0 else -0.8),8-k//3,2)
            for x,y in [(28,32),(34,31),(36,36)]:ellipse(x,y,3,4,wood[2],wood[0])
        else:
            for x,y in [(17,35),(44,28),(29,18),(36,40)]:
                branch([(32,51),(x,y)],5);ellipse(x,y,11,10,c[0])
                for j in range(-3,4):blade(x,y+3,j*.53,13-j%3,4 if b==2 else 3)
    mask=im.getchannel('A').filter(ImageFilter.MaxFilter(3));out=Image.new('RGBA',im.size,INK);out.putalpha(mask);out.alpha_composite(im);return out

if __name__=='__main__':
    sheet=Image.new('RGBA',(320,320))
    sheet.paste(make(0,3),(0,240))
    for b in range(5):
        for s in range(3):sheet.paste(make(b,s),(64*b,80*s))
    sheet.save(Path(__file__).resolve().parents[1]/'assets'/'regrowth.png')

