"""双首领：64px 原生像素，脚底 y=57。行顺序与 wild/frostwing 的 pose 一致。"""
from pathlib import Path
from PIL import Image, ImageDraw
from math import sin,cos,pi
root=Path(__file__).resolve().parents[1]

def frame(grove,row,f):
    im=Image.new('RGBA',(64,64));d=ImageDraw.Draw(im)
    dark='#241931' if grove else '#101d3d'
    def poly(points,c,outline=None):d.polygon(points,c,outline)
    def line(points,c,w=1):d.line(points,c,w)
    def oval(x,y,w,h,c,edge=None):d.ellipse((x-w,y-h,x+w,y+h),c,edge)
    def star(x,y,k,c):line([(x-k,y),(x+k,y)],c);line([(x,y-k),(x,y+k)],c);d.point((x,y),'white')
    lift=([0,1,2,2,1,0],[2,4,6,8,10,12],[7,-4,-5,-3,-1,0],[-4,-5,-3,-2,-1,0])[row][f]
    lean=[-3,-2,-1,1,1,0][f] if row==3 else 0
    x=32+lean;y=30-round(lift*.35);power=f+1 if row==1 else 0
    def shard(cx,cy,w,h,tilt=0):
        tip=(cx+tilt,cy-h);l=(cx-w,cy-h//3);r=(cx+w,cy-h//3);base=(cx,cy+3);mid=(cx,cy-h//2)
        poly([tip,l,base,r],'#2856a1',dark);poly([tip,l,mid,base],'#63b7ec');poly([mid,r,tip],'#baeeff');line([l,tip,mid,base],'#f3ffff');line([mid,r],'#6ae7ff')
    def petal(cx,cy,theta,length,width,colors):
        def at(t,w):return round(cx+length*t*cos(theta)-width*w*sin(theta)),round(cy+length*t*sin(theta)+width*w*cos(theta))
        p=[at(0,0),at(.52,-1),at(.86,-.8),at(1,0),at(.81,1),at(.45,.9)]
        poly(p,colors[0],dark);poly([p[0],p[1],p[2],p[3],at(.67,0)],colors[1]);line([p[1],p[2],p[3]],colors[2]);line([p[0],at(.65,0)],colors[2])
    if not grove:
        for s in [-1,1]:
            a=x+s*10;oval(a,49,7,8,'#21396a',dark);oval(a,55,9,3,'#16325a',dark);line([(a-6,54),(a,52),(a+5,53)],'#77cbed',2)
            shard(x+s*11,y-4,6,16+power//2,s*5);shard(x+s*17,y,5,13,s*7)
        oval(x,y+5,16,16,'#213567',dark)
        for s in [-1,1]:
            for j in range(3):
                a=x+s*(8-j);b=y+7+j*4;poly([(x,b),(a+s*6,b-6),(a+s*3,b),(x,b+4)],'#3e6692',dark);line([(x,b),(a+s*5,b-5)],'#85cded')
            a=x+s*19;b=y-4-lift//3;oval(a,b,8,8,'#314b86',dark);shard(a,b+4,7,11,s*3)
            a=x+s*(20-power);b=43-lift*2 if lift>0 else 43-lift
            line([(x+s*17,y),(a,b)],'#172649',10);oval(a,b,8,9,'#3665a7',dark);shard(a,b,6,8,s*2)
            for k in [-4,0,4]:oval(a+k,b+5,2,3,'#70c7e3',dark)
        oval(x,y-9,9,8,'#243c6a',dark);shard(x,y-10,6,10,0)
        for s in [-1,1]:line([(x+s*6,y-9),(x+s*2,y-7)],'#87ffff',2)
        shard(x,y+8,6,11);star(x,y+3,2+power//2,'#edffff')
    else:
        rose=('#ae265d','#fd6381','#ffdddd');gold=('#c64736','#ff912c','#ffe590');leaf=('#286570','#47ac94','#bbffae')
        for s in [-1,1]:
            for j in range(3):petal(x,y+3,pi/2+s*(.24+j*.36),24-j*2,6,leaf if j==1 else rose)
        for j in range(11):
            theta=j*2*pi/11-pi/2+lift*.022
            petal(x,y-4,theta,22+(j%2)*3,6,rose if j%2 else gold)
        oval(x,y+6,8,13,'#512046',dark)
        for s in [-1,1]:
            a=x+s*19;b=y+10-lift*2;line([(x,y+6),(x+s*12,y+10),(a,b)],'#44213c',4)
            line([(x+s*10,y+9),(a,b)],'#ffa448');
            for j in range(5):petal(a,b,j*2*pi/5+lift*.12,6,2,rose)
            star(a,b,2,'#fff693')
            petal(x,y+8,pi/2+s*.57,20,6,gold);petal(x,y+5,pi/2+s*.27,19,4,rose)
        oval(x,y-4,10,10,'#692151',dark);oval(x,y-3,8,7,'#281c3f');
        for s in [-1,1]:
            petal(x,y-9,-pi/2+s*.81,14,4,leaf);line([(x+s*6,y-5),(x+s*2,y-3)],'#ffe27b',2)
        petal(x,y-8,-pi/2,13,4,rose);star(x,y-9,2,'#ffef93');star(x,y+8,2+power//2,'#fdffbb')
    for i in range(4):
        t=2*pi*(i/4+f/25);r=26-power*2 if row!=3 else 14+f*2
        a=round(32+cos(t)*r);b=round(31+sin(t)*r)
        if grove:petal(a,b,t,3,1,rose)
        else:star(a,b,1+(i==0),'#89f5ff')
    return im

preview=Image.new('RGBA',(512,128),'#21314a');animation=[]
for g,name in enumerate(['glacier','bloom']):
    sheet=Image.new('RGBA',(384,256))
    for row in range(4):
        for f in range(6):
            im=frame(g,row,f);sheet.paste(im,(64*f,64*row))
            if f in (1,5):preview.alpha_composite(im,(128*row+64*(f==5),64*g))
    sheet.save(root/f'assets/{name}.png')
for row in (0,1,2,0,1,3):
    for f in range(6):
        scene=Image.new('RGBA',(144,72),'#21314a')
        for g in range(2):scene.alpha_composite(frame(g,row,f),(4+72*g,4))
        animation.append(scene.resize((576,288),Image.Resampling.NEAREST).convert('RGB'))
preview.resize((1536,384),Image.Resampling.NEAREST).save(root/'target/boss74.png')
animation[0].save(root/'target/boss74.gif',save_all=True,append_images=animation[1:],duration=130,loop=0)
