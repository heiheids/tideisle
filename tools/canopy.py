"""远岛乔木，96×112，根心 (48,106)。每列一个群系，两类树各两种树姿。"""
from pathlib import Path
from random import Random
from PIL import Image, ImageDraw, ImageFilter
from regrowth import BARK, INK

PALETTE=['233d36 376143 689639 9bc635 cfdf52 fff18a',
         '092638 0a4039 106044 178757 46b958 9deb72',
         '341833 551f39 962039 c93b28 fc712a ffc34e',
         '13223c 1a3550 235473 317795 72b4c6 cdfaff']

def tree(b,v):
    im=Image.new('RGBA',(96,112));d=ImageDraw.Draw(im)
    rng=Random(b*111+v);rand=rng.randint
    c=['#'+i for i in PALETTE[b].split()];w=['#'+i for i in BARK[b+1].split()]
    def oval(x,y,r,h,col):d.ellipse((x-r,y-h,x+r,y+h),col)
    def branch(points,width):
        for offset,size,col in [(0,width+2,INK),(0,width,w[0]),(-1,width-3,w[1]),(-2,2,w[2])]:
            d.line([(x+offset,y) for x,y in points],col,size,joint='curve')
    def clump(x,y,r):
        # 从背光叶簇到向阳处，锯齿边缘由小叶片打散。
        oval(x,y,r,r*2//3,c[0]);oval(x-1,y-2,r-2,r*2//3-1,c[1]);
        for i in range(25):
            xx=rand(-r+4,r-4);yy=rand(-r//3,r//3)
            level=max(1,min(4,3-(xx+yy*2)//8+rand(-1,0)))
            a=x+xx;t=y+yy-2
            oval(a,t,rand(3,5),rand(2,4),c[level]);d.line((a-2,t-2,a,t-3,a+1,t-2),c[level+1])
    def palm(x,y):
        for side in (1,-1):
            for j in range(4):
                length=[13,26,36,28][j];lift=[12,16,12,3][j]
                pts=[(x,y)]
                for k in range(1,length+1):
                    f=k/length;a=x+side*k;t=y-round(4*f*(1-f)*lift+f*(13*j-21+v%2*3))
                    pts.append((a,t));h=round(3+8*4*f*(1-f))
                    if k%5!=0:d.line((a,t,a+side*3,t+h),c[1+(k//3)%2],2)
                    if k%4==1:d.line((a,t,a+side*2,t+h-3),c[3+int(side<0)],2)
                d.line(pts,c[4],2);d.line(pts[:length//2],c[5])
        for dx,dy in [(-5,3),(3,4),(-1,9)]:
            oval(x+dx,y+dy,4,5,w[0]);oval(x+dx-1,y+dy-1,3,3,w[1]);oval(x+dx-2,y+dy-2,1,1,w[3])
    def fir(x,y,width,tiers):
        for i in range(tiers):
            r=width-i*4;top=y-i*12
            for j in range(-4,5):
                a=x+j*r//4;t=top+22-abs(j)*2+rand(-2,2)
                d.polygon([(x,top-13),(a-6,t-5),(a-2,t),(a+4,t-4)],c[0]);
                for k in range(3):
                    tip=t-5-k*4
                    d.polygon([(x,top-14),(a-5,tip-3),(a,tip),(a+4,tip-5)],c[k+1+int(j<0)])
                    d.line((a-4,tip-3,a-1,tip-2,a+1,tip-4),c[4+int(k==2)],2)
        d.polygon([(x,top-17),(x-7,top),(x,top-4),(x+7,top)],c[2]);d.line((x-6,top-1,x,top-17,x+2,top-8),c[5],2)
    lean=[-4,4,-3,3][v];x=48+lean
    for j in (-2,2,-1,1):
        branch([(48,71 if b==1 else 90),(48+7*j,80 if b==1 else 97),(48+j*(17 if b==1 else 11),106-abs(j)*2)],6)
    branch([(48,101),(48-lean,80),(x,55),(x,[39,45,38,47][v] if b==0 else 33)],13 if b!=0 else 10)
    if b==0:
        for y in range(57,100,6):
            a=round(48+lean*(1-(y-55)/13)) if y<80 else round(48-lean*(100-y)/20)
            d.line((a-4,y-2,a,y,a+4,y-1),w[3]);d.line((a-3,y,a,y+2,a+4,y),w[0])
        palm(x,[39,45,38,47][v]);
    elif b==3:
        if v%2==1:
            branch([(48,87),(65,64),(68,47)],7);fir(68,61,17,3)
        fir(x,62 if v<2 else 68,31 if v%2==0 else 26,4 if v<2 else 5)
    else:
        for side in (-1,1):
            end=48+side*25;branch([(48,78),(48+side*16,64),(end,40)],7)
            if b==1:
                for j in range(4):
                    a=end+rand(-8,8);h=rand(60,83);d.line((a,46,a-2,h),c[1]);
                    for t in range(51,h,4):d.line((a-1,t,a-4,t+2),c[3],2)
            else:
                d.line((48,88,50,76,46,74,47,64),c[4],2)
        for dx,dy,r in [(-22,50,19),(21,49,19),(0,56,21),(-16,34,18),(16,31,20),(0,20,19),(0,39,17)]:
            clump(48+dx+rand(-2,2),dy+rand(-2,2)+(5 if v>1 else 0),r)
    out=Image.new('RGBA',im.size,INK);out.putalpha(im.getchannel('A').filter(ImageFilter.MaxFilter(3)));out.alpha_composite(im);return out

if __name__=='__main__':
    sheet=Image.new('RGBA',(384,448))
    for b in range(4):
        for v in range(4):
            im=tree(b,v);l,t,r,h=im.getbbox();assert l>0 and t>0 and r<96 and h<112,(b,v,im.getbbox())
            sheet.paste(im,(96*b,112*v))
    sheet.save(Path(__file__).resolve().parents[1]/'assets'/'canopy.png')
