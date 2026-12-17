"""矿材 10–24。按 5×3 排列，每格 96px；所有坐标都是格内坐标。"""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter
from random import Random
from math import sin, cos, pi

ROOT = Path(__file__).resolve().parents[1]
INK = '#131829'
# 深阴影、暗面、中色、亮面、反射、辉点
METALS = [s.split() for s in (
    '#54233a #9a392c #d55a30 #ff8e50 #ffbd82 #fff0c4',
    '#252944 #414c6b #647c97 #91acc4 #b6d5e7 #ecfaff',
    '#59322f #905028 #c48139 #e5ad54 #ffcf77 #fff4bc',
    '#34476a #627eae #8dbfe0 #cae8fa #e9ffff #ffffff',
    '#773126 #c36a12 #f09c08 #ffcc21 #ffe978 #fffedb',
    '#302458 #544597 #7d6cbe #ac94ec #d2c8ff #faf3ff',
    '#123953 #166281 #1599a9 #26d2c6 #81ffe2 #eaffef')]
COAL = '#111424 #1a2131 #2d3449 #424e67 #677492 #babfdb'.split()
GEM = '#341454 #67239f #a639df #de67ff #ffa9fa #fff3ff'.split()

def poly(points,c):
    pen.polygon(points,c)

def star(x,y,k=6):
    poly([(x,y-k),(x+1,y-1),(x+k,y),(x+1,y+1),(x,y+k),(x-1,y+1),(x-k,y),(x-1,y-1)],'#ffffed')

def chunk(x,y,w,h,c,seed):
    """不规则晶粒，偏左上受光，右下保留断裂暗面。"""
    rng=Random(seed)
    rim=[]
    for i in range(8):
        a=(i+rng.uniform(-.25,.25))*pi/4
        rim.append((x+round(w*cos(a)*rng.uniform(.8,1)),y+round(h*sin(a)*rng.uniform(.8,1))))
    table=[(round(x+(u-x)*.59-w*.14),round(y+(v-y)*.52-h*.23)) for u,v in rim]
    for i,k in enumerate([2,1,0,1,2,3,4,3]):
        poly([rim[i-1],rim[i],table[i],table[i-1]],c[k])
    poly(table,c[3]);poly([table[3],table[4],table[5],table[6],table[0]],c[4])
    pen.line(table[4:7],c[5],max(1,w//10));pen.line([rim[3],table[3],table[2]],c[1],1)
    pen.line([rim[1],table[1],table[0]],c[0],1)
    pen.line(rim+[rim[0]],INK,1)

def prism(x,y,w,h,tilt,c):
    def p(a,b):return (round(x+w*a+tilt*b),round(y-b*h))
    a,b,t,e,f,g,j,k=[p(*v) for v in [(-.85,0),(-1,.76),(0,1),(1,.73),(.76,.04),(0,.7),(-.35,.07),(.43,.1)]]
    poly([a,b,t,e,f],c[1]);poly([a,b,g,j],c[3]);poly([b,t,g],c[5]);poly([g,t,e],c[4]);poly([j,g,e,k],c[2]);poly([a,p(.3,.4),f],c[1]);poly([j,p(.55,.43),k],c[3]);pen.line([b,g,j],c[5],2);pen.line([a,b,t,e,f],c[0],2)

# 背包和地表共享矿物色谱，锡矿与冶炼后的青铜不是同色。
TIN = '#183345 #255268 #37788a #55a5ae #88d5d5 #d7fff6'.split()
RUST = '#342332 #573339 #814738 #a75d46 #cd8254 #efb67d'.split()
ORES = [COAL, METALS[0], METALS[1], TIN, *METALS[3:6], GEM]

def ore(i):
    if i==0:
        for n,(x,y,w,h) in enumerate([(36,35,24,23),(65,44,21,23),(23,57,16,15),(49,61,23,22),(76,70,10,9)]):chunk(x,y,w,h,COAL,n)
        return
    if i==7:
        for x,y,w,h,t in [(40,69,12,48,-21),(51,71,15,61,5),(52,76,11,42,25),(32,76,10,31,-17),(46,81,9,36,-6)]:prism(x,y,w,h,t,GEM)
        for n,x in enumerate([23,34,55,70]):chunk(x,75,10,8,GEM,n)
        star(47,30);star(69,52,4);return
    c=ORES[i]
    rock=COAL if i!=2 else RUST
    chunk(45,48,35,33,rock,i+19);chunk(62,59,25,22,rock,i+3);chunk(25,64,16,14,rock,i)
    # 每种矿脉的走向、粒度和晶体习性不同；铜有铜绿，锡为小晶柱。
    veins=[[(18,56),(36,39),(46,43),(66,25)],[(22,32),(43,47),(49,65),(74,71)],[(24,63),(42,57),(65,52)],[(25,68),(43,41),(65,32),(72,52)],[(26,39),(40,45),(56,38),(71,61)],[(21,57),(37,48),(56,61),(71,38)]]
    path=veins[i-1];pen.line(path,c[1],8);pen.line(path,c[4],4)
    if i==1:
        for n,(x,y) in enumerate([(23,44),(55,61),(37,65)]):chunk(x,y,8,6,METALS[6],n)
    if i in (3,6):
        for j,(x,t) in enumerate([(32,-7),(45,4),(54,16)]):prism(x,61,8,32+j%2*15,t,c)
    for n,(x,y) in enumerate(path):
        r=[12,14,8,11][n] if i!=5 else [9,13,15,8][n]
        chunk(x,y,r,r-1,c,i*17+n)
    chunk(60 if i%2 else 37,71,9,7,c,i);chunk(78,76,7,5,c,i+8)
    if i>=4:star(path[1][0]-5,path[1][1]-7)

def bar(i):
    c=METALS[i]
    # 上表面和两侧按同一透视绘制，保留斜切倒角与抛光反射带。
    poly([(8,48),(57,18),(84,31),(88,54),(38,82),(7,67)],c[0])
    poly([(10,49),(37,61),(37,78),(10,65)],c[2]);poly([(39,60),(82,33),(85,52),(39,78)],c[1])
    poly([(41,61),(81,36),(82,44),(42,68)],c[2]);poly([(12,47),(57,20),(82,32),(37,59)],c[3]);poly([(15,46),(56,22),(76,31),(37,55)],c[4])
    poly([(22,43),(32,37),(48,47),(40,52)],c[5]);poly([(38,34),(41,32),(57,42),(54,44)],c[5]);poly([(62,27),(75,31),(51,45)],c[3]);pen.line([(11,47),(37,59),(82,32)],c[5],3);pen.line([(37,60),(37,78)],c[4],2)
    pen.line([(10,63),(34,75)],c[3],2);pen.line([(44,72),(80,51)],c[2],2)
    # 冶炼戳记：铜三角、铁双杠、青铜十字、银菱、金冠、钛叉、合金芯。
    stamps=[[(0,-5),(6,4),(-6,4),(0,-5)], [(-5,-4),(5,-4),(5,0),(-5,0),(-5,4),(5,4)], [(0,-5),(0,5),(0,0),(-6,0),(6,0)],[(0,-5),(6,0),(0,5),(-6,0),(0,-5)],[(-6,-4),(-3,1),(0,-4),(3,1),(6,-4),(4,4),(-4,4),(-6,-4)],[(-6,-5),(6,5),(0,0),(-6,5),(6,-5)],[(-6,4),(0,-5),(6,4),(0,0),(-6,4)]]
    for dy,col in [(1,c[5]),(0,c[0])]:pen.line([(46+x,38+y+dy) for x,y in stamps[i]],col,2)
    for k in range(i%3+1):pen.line([(16+6*k,55+3*k),(16+6*k,61+3*k)],c[0],2)
    if i==6:pen.line([(45,65),(59,57),(62,59),(81,47)],c[5],2)
    if i>=3:star(71,39,6)

def make():
    global pen
    sheet=Image.new('RGBA',(480,288))
    for i in range(15):
        tile=Image.new('RGBA',(96,96));pen=ImageDraw.Draw(tile)
        if i<8:ore(i)
        else:bar(i-8)
        outline=Image.new('RGBA',tile.size,INK);outline.putalpha(tile.getchannel('A').filter(ImageFilter.MaxFilter(5)))
        outline.alpha_composite(tile);sheet.paste(outline,(i%5*96,i//5*96))
    sheet.save(ROOT/'assets'/'minerals.png')

if __name__=='__main__':make()
