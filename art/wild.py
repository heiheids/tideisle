"""Original 32px wildlife. Columns: pause, four gait phases, spring / pounce.
Run with Pillow: python art/wild.py. Silhouettes gain a single ink pixel after posing.
"""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter
from math import sin

INK = '#212539'
IVORY = '#fff3cd'
SHELL = '#b6bac4'
ATLAS = Image.new('RGBA', (32*6, 32*10))


def pose(row, col):
    img = Image.new('RGBA', (32,32))
    pen = ImageDraw.Draw(img)
    def line(c,*points,w=1): pen.line(points, fill=c, width=w)
    def box(c,x,y,u,v): pen.rectangle((x,y,u,v),fill=c)
    def oval(c,x,y,u,v): pen.ellipse((x,y,u,v),fill=c)
    def poly(c,*points): pen.polygon(points,fill=c)
    def eye(x,y):
        box(INK, x,y,x+1,y+2); line('#fcfcff',x,y,x,y)
    swing = (0,2,0,-2,0,3)[col]
    step = int(col in (2,4))
    jump = int(col == 5)
    if row in (1,4,5,7): # Deer, goat, boar and wolf share a bone rig, not a silhouette.
        light,fur,shadow,dark = ('#ffc982 #dd8352 #b15a3c #683e3d',
                                '#fff6dd #edddbd #c2a58e #735764',
                                '#e99a5d #a45e40 #683c39 #442e35',
                                '#b9d9e3 #7685ad #4b507e #343253')[(1,4,5,7).index(row)].split()
        y = {1:13,4:15,5:16,7:15}[row]+step+jump
        for x,amt in [(10,-swing),(18,swing),(8,swing),(16,-swing)]:
            front = x in (8,16)
            a = x+amt
            b = 29-int((amt>0 and col==1) or (amt<0 and col==3))-jump
            line(INK, x,y+4,a,b,w=4)
            line(fur if front else dark,x,y+5,a,b-1,w=3)
            box(dark,a-1,b-1,a+2,b)
        if row==7:
            poly(shadow, 9,y+1,6,y,1,y+7,3,y+10,6,y+9,10,y+6)
            line(fur,2,y+6,7,y+1,10,y+1,w=2); line(IVORY,2,y+7,4,y+9,w=2)
        elif row==5:
            line(dark,8,y+5,4,y+3,4,y,2,y,2,y+2)
        else:
            poly(IVORY,8,y+2,3,y-2,4,y+2,8,y+5)
        oval(shadow,5,y,21,y+9); oval(fur,6,y,21,y+7)
        line(light,8,y+1,15,y+1)
        if row==1:
            for a,b in [(8,3),(10,5),(12,3),(15,4)]: box(IVORY,a,y+b,a+1,y+b)
            oval(IVORY,6,y+4,8,y+7)
        if row==5:
            poly(dark, 7,y+1,11,y-2,13,y-1,15,y-3,17,y-2,19,y-4,25,y+1)
            for x in (10,13,16): line(light,x,y,x-2,y+3)
        n = {1:7,4:6,5:1,7:4}[row]
        z = y-n
        poly(fur,15,y+2,19,z+2,24,z+3,20,y+6,15,y+6)
        poly(IVORY if row!=5 else shadow,17,y+7,24,z+2,22,y+5,19,y+9)
        if row==7:
            poly(shadow,14,y+6,17,z,14,z+2,17,z-1,18,z-5,22,z,25,z-4,26,z+4)
            poly('#ed937c',19,z,19,z-3,21,z+1)
            line(light,15,y,18,z+1); line(fur,14,y+4,18,z+2,w=2)
        elif row==4:
            for x in (19,23):
                line(dark,x,z+1,x-1,z-4,x-5,z-6,w=2)
                line('#e7ae69',x-1,z-1,x-2,z-4,x-4,z-5)
            poly(IVORY,21,z+5,26,z+5,23,z+12)
        elif row==1:
            line(dark,21,z,21,z-3,19,z-5,w=2); line(dark,21,z-2,24,z-4)
        if row!=7:
            poly(shadow,21,z,15,z-2,16,z+1,20,z+3)
            line('#fdad87',16,z-1,19,z+1)
        oval(shadow,18,z,26,z+8); oval(fur,19,z,26,z+6)
        line(light,21,z,24,z)
        oval(IVORY if row!=5 else '#d58664',22,z+4,29,z+7)
        if row==5:
            box('#f5a777',27,z+3,29,z+7); line(dark,28,z+5,28,z+6)
            poly(IVORY,22,z+7,24,z+4,24,z+8)
        else: box(INK,28,z+4,29,z+5)
        eye(23,z+2)
        if row==7: line('#ffc757',23,z+3,24,z+3)
    elif row==0: # Rabbit
        y=16-step*2-jump*3
        for x in (12,19): oval('#caa5a2',x+swing,y+11,x+swing+5,y+13)
        oval(IVORY,4,y+5,9,y+10); oval(SHELL,8,y+2,21,y+12); oval('#fff6e1',8,y+2,20,y+10)
        oval(IVORY,15,y,26,y+9); oval('#fff9eb',9,y+6,15,y+12)
        for x in (17,22):
            a=x-3-swing
            line(SHELL,a,y-9,x,y+1,w=4); line(IVORY,a,y-9,x,y+1,w=3)
            line('#fa9a9e',a,y-8,x,y-2)
        eye(22,y+3); line('#d95c75',26,y+6,27,y+6); line('#ffb29e',20,y+6,21,y+6)
    elif row==2: # Jungle fowl
        y=11+step
        for x,s in [(13,swing),(17,-swing)]:
            line('#fc9f36',x,y+12,x+s,29,x+s+3,29,w=2)
        for c,h in [('#164a56',2),('#19666b',5),('#49a18c',8)]:
            poly(c,13,y+11,6,y+h,3,y+h+2,6,y+h-2,10,y+h-1,14,y+h+3)
        oval('#994335',8,y+5,22,y+15); oval('#ef7a30',10,y+6,22,y+13)
        oval('#ba4a2c',9,y+7,16,y+12); line('#ffbd43',10,y+8,14,y+9)
        for i in (16,19,22): oval('#d7323f',i,y-4,i+3,y+1)
        oval('#ffbc4c',16,y-1,24,y+8); oval('#e04431',22,y+5,24,y+9)
        poly('#ffd357',24,y+2,28,y+4,24,y+5); eye(21,y+1)
    elif row==3: # Beach tortoise
        y=16+step
        for x,s in [(8,swing),(18,-swing)]: oval('#6c9a3a',x+s,y+8,x+4+s,29)
        oval('#f6c361',4,y+3,24,y+11); oval('#315745',5,y,23,y+10)
        for a,b in [(6,5),(10,2),(14,5),(18,3)]:
            oval('#55a452',a,y+b,a+4,y+b+4); line('#aadd5c',a+1,y+b,a+3,y+b)
        oval('#a7bc49',21,y+3,28,y+10); line('#e7e47d',23,y+4,26,y+4); eye(25,y+5)
    elif row==6: # Yellow-banded island viper
        for i in range(18):
            x=i+3; y=25+round(1.3*sin(i*.6+col))
            c='#44b96c' if i%6>1 else '#f6c24c'
            oval('#156051',x-1,y-1,x+2,y+3); line(c,x,y-1,x,y+1)
        y=11+step*2+jump*4
        line('#16665b',16,26,22,22,19,y+3,w=6); line('#75da69',17,25,21,21,18,y+3,w=3)
        line('#ffd365',18,19+step,22,18+step,w=2)
        oval('#277759',15,y,26,y+7); oval('#60d761',15,y,26,y+5)
        line('#beec6e',18,y,22,y); box('#ffe651',21,y+2,23,y+4); line(INK,22,y+2,22,y+4)
        if col!=0: line('#ff5063',26,y+5,29,y+5,30,y+4); line('#ff5063',29,y+5,30,y+6)
    elif row==8: # Nightwalker: overlong forearms, shell mask, shaggy indigo fur, kelp belt
        y=step+jump*2
        for x,s in ((19,swing),(13,-swing)):
            line('#342d54',x,19+y,x+s,28,x+s+3,28,w=5)
            line('#694968',x-1,23+y,x+s-1,27,x+s+2,27,w=2)
        end=26-jump*10
        line('#433764',21,12+y,25,16+y,27,end,w=5)
        line('#ac6967',26,end,29,end,w=3)
        poly('#614061',7,13+y,13,8+y,21,9+y,24,15+y,21,21+y,10,21+y)
        for dx in (0,4,8): line('#946273',12+dx,14+y,14+dx,15+y)
        poly('#204158',9,18+y,22,18+y,25,24+y,19,22+y,17,25+y,13,22+y,8,24+y)
        line('#4d9c95',10,19+y,16,21+y,22,19+y); box('#f3bb5d',15,20+y,17,21+y)
        arm=9+swing*2+jump*7
        line('#312e54',10,13+y,6,17+y,arm,24+y,w=6)
        line('#55457b',9,12+y,5,17+y,arm-1,22+y,w=3)
        box('#92586a',arm-2,23+y,arm+2,25+y)
        for a in (-2,0,2): box('#f9cd8f',arm+a,26+y,arm+a,27+y)
        poly('#292948',4,15+y,8,8+y,6,8+y,12,4+y,12,2+y,17,3+y,20,1+y,25,5+y,26,12+y,21,17+y,14,14+y,11,16+y,10,13+y)
        line('#735b96',7,11+y,13,5+y,18,5+y,21,3+y,25,6+y,w=2)
        line('#a489b5',10,7+y,13,5+y,16,5+y)
        poly('#e7bb7e',14,7+y,19,8+y,24,6+y,24,12+y,21,16+y,17,14+y)
        poly('#352643',15,8+y,20,10+y,24,8+y,23,12+y,17,12+y)
        line('#ff572e',17,10+y,19,11+y,w=2); line('#ff572e',22,11+y,23,10+y,w=2)
        line('#ffe873',17,10+y,18,10+y); box('#ffe873',23,10+y,23,10+y)
        for x in (19,21): line('#764056',x,13+y,x,14+y)
    else: # Gulls
        h=(0,-5,0,6,0,-5)[col]
        poly('#8f9ebc',14,18,18,10-h,25,8-h,21,13-h,18,20)
        poly('#fcf8df',6,16,14,18,19,16,22,13,25,15,22,19,16,21,8,19)
        poly('#fff9e4',17,17,10,10+h,2,9+h,9,13+h,13,19)
        line('#8294af',3,9+h,7,10+h); line('#fca643',24,16,28,17,w=2); box(INK,22,15,22,15)
    ink=Image.new('RGBA',img.size,INK)
    ink.putalpha(img.getchannel('A').filter(ImageFilter.MaxFilter(3)))
    ink.alpha_composite(img)
    return ink


if __name__=='__main__':
    for r in range(10):
        for f in range(6): ATLAS.alpha_composite(pose(r,f),(f*32,r*32))
    ATLAS.save(Path(__file__).resolve().parents[1]/'assets'/'wild.png')
