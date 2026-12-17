"""世界工业设备独立图集。中心的 48 像素与 effects.rs 的动效锚点一致。
物品栏沿用旧图标。边缘透明区用于接地投影，机脚和仪表都不超出占地。
"""
from pathlib import Path
from PIL import Image, ImageDraw

ink='#172135'
coal='#293347'
metal=('#496079','#859db0','#d4e4e5')
copper=('#844023','#d47938','#ffcb77')
blue=('#1b485b','#27777d','#74cbb9')
brick=('#643039','#ad4f37','#ec9857')
sun='#ffdd79'
white='#fff5ce'
aqua='#7ff4df'
canvas=Image.new('RGBA',(56*11,56))

def rect(x,y,w,h,color):
    if w<=0 or h<=0: return
    d.rectangle((x+4,y+4,x+w+3,y+h+3),color)

def line(points,c,w=1):
    d.line([(x+4,y+4) for x,y in points],c,w,joint='curve')

def oval(x,y,rx,ry,col):
    d.ellipse((x-rx+4,y-ry+4,x+rx+4,y+ry+4),col)

def panel(x,y,w,h,pal=metal):
    lo,mid,hi=pal
    rect(x,y,w,h,ink)
    rect(x+1,y+1,w-2,h-2,lo)
    rect(x+1,y+1,w-3,h-4,mid)
    rect(x+2,y+1,w-4,1,hi)
    rect(x+1,y+2,1,h-5,hi)
    rect(x+w-2,y+3,1,h-4,coal)

def pipe(pts,pal=copper):
    line(pts,ink,6)
    line(pts,pal[0],4)
    line([(x-1,y-1) for x,y in pts],pal[1],3)
    line([(x-1,y-2) for x,y in pts],pal[2])

def tank(x,y,r,h,pal):
    lo,mid,hi=pal
    oval(x,y+h,r,4,ink)
    rect(x-r,y,r*2+1,h,ink)
    rect(x-r+1,y,r*2-1,h,lo)
    oval(x,y+h-1,r-1,3,lo)
    rect(x-r+1,y,r+2,h,mid)
    rect(x-r+2,y,2,h,hi)
    oval(x,y,r,4,ink)
    oval(x,y,r-1,3,hi)
    oval(x,y+1,r-2,2,mid)
    for j in [y+5,y+h-4]:
        rect(x-r,j,2*r+1,2,coal)
        rect(x-r+2,j,r+1,1,hi)

def wheel(x,y,r,pal=metal):
    for z,c in [(r,ink),(r-1,pal[0]),(r-2,pal[1]),(r-4,coal)]:
        oval(x,y,z,z,c)
    for i,j in [(0,1),(1,0),(1,1),(1,-1)]:
        k=int((r-2)*(0.72 if i*j else 1))
        line([(x-k*i,y-k*j),(x+k*i,y+k*j)],pal[1],2)
    oval(x,y,3,3,ink)
    oval(x-1,y-1,2,2,pal[2])

def vent(x,y,w,n):
    for j in range(n):
        rect(x,y+j*3,w,2,ink)
        rect(x,y+j*3+2,w,1,metal[1])

def furnace(electric):
    panel(7,11,34,31,copper if electric else brick)
    for i in range(3):
        panel(10+i*10,13,10,7,brick)
    for j in range(3):
        for x in [7,34]:
            panel(x,20+7*j,7,7,brick)
    x,y=(21,30) if electric else (24,33)
    oval(x,y-3,10,10,coal)
    rect(x-10,y-4,21,10,coal)
    oval(x,y-3,8,8,ink)
    rect(x-8,y-3,17,8,ink)
    rect(x-7,y+2,15,2,'#aa3822')
    rect(x-3,y+1,6,2,'#ff9234')
    panel(x-11,y+5,23,4,metal)
    if electric:
        panel(34,11,9,29,blue)
        for y in (16,24,32):
            oval(38,y,2,2,ink)
            rect(37,y-1,2,2,sun)
    else:
        for x in [11,33]:
            panel(x,7,5,8,copper)
    tank(24,4,9,9,metal)
    oval(24,4,6,2,ink)

for n,id in enumerate([404,405,406,408,409,410,411,412,415,417,418]):
    tile=Image.new('RGBA',(56,56))
    d=ImageDraw.Draw(tile)
    oval(25,46,26,5,(15,24,35,118))
    for x in (4,34):
        panel(x,39,10,10,metal)
        rect(x+2,46,6,2,ink)
    panel(1,34,46,12,metal)
    rect(2,41,44,3,coal)
    rect(3,42,32,1,metal[0])
    for x in [4,41]:
        rect(x,41,2,2,metal[2])
    if id==404:
        pipe([(5,33),(5,9),(39,9),(39,32)])
        panel(2,10,13,23,blue)
        panel(33,16,12,18,blue)
        panel(12,19,7,10)
        panel(30,20,6,9)
        rect(18,22,13,4,ink)
        rect(19,23,11,2,sun)
        panel(4,28,39,10)
        wheel(25,30,7,copper)
        vent(5,15,7,3)
    elif id==405:
        pipe([(10,25),(10,7),(35,7),(35,27)])
        tank(12,14,10,23,copper)
        tank(35,18,9,20,blue)
        panel(7,17,10,18,metal)
        rect(10,20,4,11,ink)
        for y in [21,24,27]:
            rect(11,y,2,2,sun)
        oval(35,27,4,5,ink)
        oval(34,28,2,3,aqua)
    elif id in (406,412):
        furnace(id==412)
    elif id==408:
        for x in (6,37):
            panel(x,8,6,28)
            for y in range(13,35,5):
                rect(x+1,y,4,2,ink)
        panel(2,5,44,11,blue)
        panel(13,2,22,11,copper)
        panel(15,12,18,7)
        for j in range(5):
            panel(15+j*2,17+j*4,18-4*j,5,metal)
        for x in (3,32):
            panel(x,32,13,9,copper)
            vent(x+3,34,7,2)
    elif id==409:
        pipe([(7,36),(7,12),(36,12),(36,37)])
        panel(4,19,30,21,blue)
        wheel(18,27,12,blue)
        panel(31,13,10,25,metal)
        rect(34,16,4,17,ink)
        rect(35,18,2,14,'#3387a1')
        oval(17,10,8,8,ink)
        oval(17,10,6,6,white)
        line([(17,10),(21,7)],'#b22d27',2)
    elif id==410:
        panel(4,12,13,23,blue)
        panel(8,6,7,14,metal)
        panel(1,4,17,6,copper)
        panel(4,28,38,12,metal)
        for j in range(3):
            oval(11,22+j*6,6,4,ink)
            oval(11,22+j*6,5,3,copper[1])
            oval(10,21+j*6,3,1,copper[2])
        wheel(25,30,8,copper)
        vent(34,32,5,2)
    elif id==411:
        # 双排气筒、散热栅和发电线圈。闪电只是小铭牌，灯和电弧由游戏状态驱动。
        for x,h in [(28,10),(38,13)]:
            panel(x,1,7,h+6)
            panel(x-1,1,9,5,copper)
            rect(x+1,2,5,1,ink)
        pipe([(6,23),(6,9),(29,9),(29,25)])
        panel(2,12,43,28,blue)
        panel(4,15,22,21,metal)
        vent(8,18,14,5)
        panel(26,13,17,24,copper)
        rect(28,16,13,17,ink)
        line([(36,17),(30,25),(37,25),(31,32)],sun,2)
        for x in (5,12,19):
            rect(x,37,4,2,copper[2])
    elif id==415:
        # 横向加筋箱盖、铜制角包和对开的深色箱门。
        panel(0,5,47,38,blue)
        panel(1,4,45,14,metal)
        for x in range(7,43,6):
            line([(x,7),(x-2,13)],metal[0],2)
            line([(x+1,7),(x-1,13)],metal[2])
        for x in (2,24):
            panel(x,17,22,25,blue)
            for j in range(3):
                rect(x+4+j*5,21,3,16,blue[0])
                rect(x+4+j*5,21,1,14,blue[2])
        for x in (1,41):
            for y in (5,32):
                panel(x,y,6,10,copper)
        panel(16,24,16,10,metal)
        panel(21,23,6,12,copper)
    elif id==417:
        panel(3,6,41,34,blue)
        panel(7,2,14,9,copper)
        panel(5,11,30,26,metal)
        wheel(15,24,10,metal)
        wheel(26,17,9,copper)
        wheel(26,30,6,blue)
        panel(35,10,9,29,copper)
        vent(37,16,5,5)
    elif id==418:
        panel(3,7,41,33,blue)
        tank(24,17,17,17,metal)
        oval(24,18,17,10,ink)
        oval(24,18,15,8,copper[1])
        oval(24,19,13,6,'#7e322c')
        for x,y,c in [(16,17,sun),(25,20,aqua),(30,16,sun),(20,21,'#ec6b33')]:
            oval(x,y,2,2,c)
        panel(18,30,12,8,copper)
        rect(21,32,6,3,ink)
    # 一颗端子与横梁，预留供电、润滑两盏状态灯。
    if id in (408,409,410,411,412,417,418):
        panel(5,1,5,11 if id==412 else 8,metal)
        panel(0,-2,15,7,metal)
        rect(2,0,11,3,coal)
    canvas.paste(tile,(n*56,0))

canvas.save(Path(__file__).resolve().parents[1]/'assets'/'factory.png')
