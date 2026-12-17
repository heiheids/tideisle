"""在旧图集旁扩展季节资源。先生成 seasons.png，再运行此脚本。"""
from pathlib import Path
from random import Random
from PIL import Image,ImageDraw
root=Path(__file__).resolve().parents[1]
a=root/'assets'
def expand(name,w,h):
    out=Image.new('RGBA',(w,h));out.paste(Image.open(a/(name+'.png')),(0,0));return out
ore=expand('outcrops',576,720)
trees=expand('regrowth',448,320)
fruit=expand('berries',448,192)
canopy=Image.open(a/'seasons.png')
preview=Image.new('RGBA',(576,320),'#192e43')
for zone in range(2):
    snow=zone==0
    # 只在背风面附着雪和枝叶，矿晶本身保留材质色。
    for row in range(3):
        for col in range(9):
            rand=Random(1000*zone+100*row+col).randint
            x=64*min(col,7);y=row*80
            tile=ore.crop((x,y,x+64,y+80)) if col!=8 else Image.new('RGBA',(64,80))
            d=ImageDraw.Draw(tile)
            if col==8:
                for cx,cy,r in [(31,53,21),(16,63,12),(48,64,11)]:
                    cx+=rand(-2,2);cy-=rand(0,4)
                    colors=['#273455','#40577a','#86a6bd','#a8cdd1'] if snow else ['#432e43','#7d5353','#b67555','#e2ae79']
                    polygon=[(cx-r,cy),(cx-r//2,cy-r),(cx+r//3,cy-r+2),(cx+r,cy),(cx+r//2,cy+r),(cx-r//2,cy+r)]
                    d.polygon(polygon,colors[0]);d.polygon(polygon[:4]+[(cx,cy+r//2)],colors[1]);d.polygon(polygon[:3]+[(cx,cy)],colors[2]);d.line(polygon[:3],colors[3],2)
            edge=[]
            for i in range(4,60):
                top=next((j for j in range(1,73) if tile.getpixel((i,j))[3]>180),None)
                if top is not None:edge.append((i,top))
            if snow:
                for i,j in edge:
                    if col not in (0,8) and 19<i<44 and j<45:continue
                    d.line((i,j-2,i,j+rand(1,4)),'#799cc7');d.line((i,j-3,i,j+1),'#d2effc');d.point((i,j-3),'#ffffff')
                for i in [11,17,46,50]:
                    j=dict(edge).get(i,62);d.polygon([(i-1,j),(i+1,j),(i,j+rand(5,10))],'#c6f9ff')
            else:
                for i,j in edge:
                    if i<19 or i>43:d.line((i,j-1,i,j+rand(0,3)),rand(0,1) and '#7b9748' or '#abb648')
            for n in range(19):
                i=rand(5,22) if n%2 else rand(41,58);j=rand(66,75)
                c=('#94b9d6','#e6fcff') if snow else [('#b93432','#ff9645'),('#d75d82','#ffcfce')][n%2]
                d.polygon([(i-2,j),(i,j-2),(i+2,j),(i-1,j+1)],c[0]);d.line((i,j-1,i+2,j-2),c[1])
            ore.paste(tile,(64*col,240*(zone+1)+80*row))
            if row==0:preview.alpha_composite(tile,(64*col,zone*160))
    for row in range(4):
        tile=Image.new('RGBA',(64,80));d=ImageDraw.Draw(tile)
        if row==0:
            d.polygon([(19,57),(45,57),(48,70),(54,74),(38,72),(28,76),(10,73),(17,68)],'#482437')
            for i in range(19,46,4):d.line((i,58,i+(i-32)//4,70),'#95614e',2)
            for radius,c in [(15,'#d9faff' if snow else '#c07654'),(11,'#693742'),(9,'#f4be80'),(6,'#a55e4a'),(4,'#f6cc8f')]:d.ellipse((32-radius,57-radius//2,32+radius,57+radius//2),c)
            for i in range(5):d.line((12+i*9,70,18+i*9,68),'#d9faff' if snow else '#ff7474',2)
        else:
            x=384+zone*96;y=(0 if row==1 else (row-2)*2)*112
            w,h=(30,36) if row==1 else (56,68)
            tile.paste(canopy.crop((x,y,x+96,y+112)).resize((w,h),Image.Resampling.NEAREST),((64-w)//2,77-h))
        trees.paste(tile,(320+zone*64,row*80));preview.alpha_composite(tile,(row*64,zone*160+80))
    for stage in range(3):
        tile=Image.new('RGBA',(64,64));d=ImageDraw.Draw(tile);rand=Random(721+zone).randint
        colors=['#163550','#225c76','#468ea2','#a5d6e4','#f4ffff'] if snow else ['#422642','#7e3444','#bd553c','#ee9243','#ffd890']
        for x,y in [(32,25),(17,37),(49,39),(30,44)]:
            d.line((32,59,x,y),'#613347',3)
            for i in range(58):
                u=x+rand(-9,9);v=y+rand(-6,6)-i//8;k=i//15
                d.polygon([(u-4,v),(u-2,v-4),(u+4,v-3),(u+1,v+3)],colors[k]);d.line((u-3,v,u,v-3),colors[k+1])
        if stage:
            for x,y in [(26,18),(38,23),(13,35),(23,40),(44,36),(53,31),(32,46),(29,30)]:
                if stage==1:
                    d.ellipse((x-4,y-4,x+4,y+4),'#68446a')
                    for i,j in [(0,2),(0,-2),(2,0),(-2,0)]:d.ellipse((x+i-1,y+j-1,x+i+1,y+j+1),'#ffa9ce' if snow else '#fff3ef')
                    d.point((x,y),'#ffaa30')
                else:
                    for u,v in [(x,y),(x+4,y+3)]:
                        d.ellipse((u-3,v-3,u+3,v+3),'#4a183b');d.ellipse((u-2,v-2,u+2,v+1),'#ff374d' if snow else '#ae69fb');d.line((u-1,v-1,u,v-1),'#ffffff')
        fruit.paste(tile,(320+zone*64,stage*64));preview.alpha_composite(tile,(320+stage*64,zone*160+94))
for name,img in [('outcrops',ore),('berries',fruit),('regrowth',trees)]:img.save(a/('season_'+name+'.png'))
preview.resize((1152,640),Image.Resampling.NEAREST).save(root/'target/resources73.png')
