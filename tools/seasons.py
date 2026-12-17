"""保留原图集；额外两列为覆雪冷杉、花樱与红枫。"""
from pathlib import Path
from PIL import Image, ImageDraw
from random import Random
root=Path(__file__).resolve().parents[1]
out=Image.new('RGBA',(576,448));out.paste(Image.open(root/'assets/canopy.png'),(0,0))
for row in range(4):
 for snow in (True,False):
    rng=Random(868+row+snow*17);rand=rng.randint
    im=Image.new('RGBA',(96,112));d=ImageDraw.Draw(im)
    def line(a,b):
        for c,w in [('#382336',6),('#77444a',4),('#ba7555',1)]:d.line([a,b],fill=c,width=w)
    for dx in [-17,-10,10,17]:line((48,89),(48+dx,rand(96,102)))
    line((48,98),(48,30))
    if snow:
        for j in reversed(range(6)):
            y=6+j*11+row*2;x=48+(row-2)*(6-j);w=10+j*5-row
            for k in range(-4,5):
                a=x+w*k//4;b=y+rand(16,23)-abs(k)
                for dy,c in [(7,'#1b3652'),(4,'#285f75'),(2,'#7cabc9'),(0,'#c4e3f6')]:
                    d.polygon([(x,y+dy),(a-7,b+dy-5),(a,b+dy),(a+6,b+dy-6)],c)
                d.line([(x,y),(a-5,b-6),(a,b-3)],'#fffdf7',2)
                for _ in range(4):d.point((a+rand(-5,5),b+rand(1,6)),'#e8ffff')
    else:
        colors=['622b4a b74259 e37791 ffacc1 fff1dd','662148 b53871 eb6995 ffafbd fff6ef','522137 902738 d84024 ff7425 ffd863','623532 b64817 ec8523 ffc448 fff090'][row].split()
        groups=[]
        for j in range(3):
            for i in range(-2+j,3-j):
                x=48+14*i+rand(-5,5);y=58-j*17+rand(-6,6)
                line((48,rand(65,80)),(x,y));groups.append((x,y))
        for x,y in groups:
            for n in range(35):
                a=x+rand(-10,10);b=y+rand(-9,8)-n//6
                r=rand(4,8);idx=min(3,n//10)
                d.ellipse((a-r,b-r+2,a+r,b+r),'#'+colors[idx]);
                for _ in range(6):
                    u=a+rand(-r,r);v=b+rand(-r,0);d.line((u,v,u+2,v-1),'#'+colors[idx+1])
    out.paste(im,(384 if snow else 480,row*112))
out.save(root/'assets/seasons.png')
preview=Image.new('RGBA',(384,224),'#22364a')
for j in range(4):
 for i in range(2):preview.alpha_composite(out.crop((384+i*96,j*112,480+i*96,j*112+112)),(96*j,i*112))
preview.resize((768,448),Image.Resampling.NEAREST).save(root/'target/seasons72.png')
