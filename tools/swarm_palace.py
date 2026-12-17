"""水母宫。海洋生物用深蓝轮廓内阴影与水色反光，首领改用长伞、鳍冠和腕带。"""
from math import sin, cos, tau
from swarm_art import INK, BRASS, TIDE, PLUM, RED, GLOW, SIDES

IRIS = ('#332d66','#515595','#8886cc','#c5c0f0')
CORAL = ('#703052','#ad4463','#e7757b','#ffb095')


def tentacles(p,y,boss=False):
    for j in (-3,3,-1,1,0,-2,2):
        ramp = [CORAL,IRIS,TIDE,IRIS][abs(j)]
        points=[]
        for k in range(8-abs(j)//2):
            x=32+j*5+round(sin(p.t+j+k*.85)*(2+k*.48))
            b=y+k*3+round(1.5*cos(p.t+j+k*.5))
            points.append((x,b))
        p.tube(ramp,4 if boss else 3,*points)
        x,b=points[-1]; p.oval(x,b,2,2,ramp[3],ramp[1])
        for x,b in points[1::2]:p.d.point((x,b),ramp[3])


def jelly(p):
    y=28+p.bob
    tentacles(p,y+5)
    r=20-p.sway
    p.shell(32,y,r,14,TIDE)
    p.oval(32,y+3,r-3,10,TIDE[1]);p.oval(32,y+5,r-5,8,TIDE[0])
    for i in range(-2,3):
        a=32+i*8;b=y+9-abs(i)
        p.shell(a,b,5,4,IRIS)
    for s in SIDES:
        p.line(TIDE[3],(32+s*3,y-12),(32+s*9,y-8),(32+s*12,y-1),w=2)
        p.oval(32+s*6,y+2,3,4,INK); p.oval(32+s*6,y+1,1,2,TIDE[3])
        p.oval(32+s*15,y,2,1,TIDE[3]);p.d.point((32+s*16,y-3),GLOW)
    p.line(GLOW,(20,y-6),(24,y-9),(27,y-9),w=2)
    p.oval(33,y-7,2,2,TIDE[3])


def crab(p):
    y=38+p.bob//2
    for s in SIDES:
        for j in range(3):
            t=p.t+j*2.1+s*1.6
            a=32+s*(21-j*4);u=a+s*2+round(2*sin(t));v=50+j*2+round(2*cos(t))
            p.tube(RED,4,(32+s*6,y+3),(a,y+2*j),(u,v),(u+s*2,v+1))
            p.oval(a,y+2*j,2,2,BRASS[2],RED[0])
        a=32+s*20; b=y-13+s*p.sway*2; tip=b-11-p.bob
        p.tube(RED,6,(32+s*10,y+1),(a+s*4,y-2),(a,b))
        p.shell(a,b,8,8,RED)
        p.poly(RED[2],(a-s*7,b),(a-s*6,tip),(a-s,b-5),(a,b+1),edge=RED[0])
        p.poly(RED[2],(a,b+2),(a+s*4,b-6),(a+s*8,b-11),(a+s*8,b),(a+s*4,b+4),edge=RED[0])
        p.line(BRASS[3],(a+s*7,b-8),(a+s*6,b-2),(a+s*4,b+1),w=2)
        p.line(BRASS[3],(a-s*5,tip+3),(a-s*3,b-4))
    p.shell(32,y,17,11,RED)
    p.poly(BRASS[1],(19,y+2),(25,y+4),(32,y+3),(40,y+4),(45,y+2),(40,y+8),(25,y+8))
    for s in SIDES:
        x=32+s*8
        p.tube(RED,5,(x,y-3),(x+s*2,y-10))
        p.oval(x+s*2,y-10,4,5,INK,RED[0]);p.oval(x+s*2,y-11,2,2,BRASS[3])
        p.d.point((x+s*2,y-12),GLOW)
        p.line(RED[0],(x,y+4),(x-s*3,y+6),(32,y+7))
        for j in range(3):p.oval(x+s*j*2,y+j-3,1,1,BRASS[3])
    p.jewel(32,y-3,4,BRASS)


def star(p):
    # 五腕逐个弯曲，中心盘不旋转，末帧回到首帧时不跳角。
    for j in range(5):
        a=j*tau/5-tau/4+.15*sin(p.t)
        bend=round(4*sin(p.t+j*tau/5))
        def at(r,k):
            return (32+round(r*cos(a)-k*sin(a)),33+p.bob+round(r*sin(a)+k*cos(a)))
        tip=at(24,bend)
        p.poly(CORAL[0],at(4,-9),at(14,-6),tip,at(17,5),at(4,9))
        p.poly(CORAL[2],at(5,-7),at(14,-5),tip,at(15,3),at(7,6))
        p.line(CORAL[3],at(6,-5),at(14,-4),tip,w=2)
        for k in range(3):
            x,y=at(11+4*k,bend*k//3)
            p.oval(x,y,2,2,BRASS[2],RED[1]);p.d.point((x,y-1),BRASS[3])
    p.shell(32,33+p.bob,10,9,BRASS)
    p.oval(32,33+p.bob,7,7,RED[0],INK)
    p.jewel(32,33+p.bob,6)


def emperor(p):
    y=28+p.bob//2
    tentacles(p,y+7,True)
    for s in SIDES:
        a=32+s*25;v=y-13+p.sway*2
        p.poly(IRIS[1],(32,y+9),(a,v),(a-s,y+5),(a-s*8,y+13),edge=INK)
        for j in range(3):
            p.line(TIDE[2],(32+s*12,y+10),(a-s*(1+j),v+4+j*5),w=3)
            p.line(TIDE[3],(32+s*12,y+9),(a-s*(1+j),v+4+j*5))
        # 外侧的口腕比内侧触须更宽，卷向外侧。
        b=y+17+s*p.sway
        p.tube(IRIS,6,(32+s*12,y+4),(a-s*7,b),(a-s,b),(a-s,b-5))
        p.oval(a-s,b-5,2,2,TIDE[3])
    p.shell(32,y,20,16,TIDE)
    p.oval(32,y+2,17,12,TIDE[0]);p.oval(32,y+3,14,10,INK)
    for s in SIDES:
        for i in range(3):
            x=32+s*(16-i*5);b=y+6+i*3
            p.shell(x,b,6,5,IRIS)
            p.line(IRIS[3],(x-s*4,b+2),(x,b+4),(x+s*4,b+1))
        p.line(TIDE[2],(32+s*3,y+2),(32+s*10,y-2),w=4)
        p.line(GLOW,(32+s*4,y+1),(32+s*9,y-2),w=2)
        p.poly(TIDE[1],(32,y-5),(32+s*11,y-18),(32+s*16,y-11),(32+s*12,y-4),(32+s*7,y-5),edge=INK)
        p.line(TIDE[3],(32+s*11,y-16),(32+s*13,y-11),(32+s*6,y-7),w=2)
        p.jewel(32+s*16,y-2,4,BRASS)
        p.poly(BRASS[1],(32,y-6),(32+s*8,y-20),(32+s*9,y-14),(32+s*18,y-21),(32+s*14,y-10),(32,y-2),edge=INK)
        p.line(BRASS[3],(32+s*16,y-18),(32+s*12,y-11),(32,y-5),w=2)
    p.poly(BRASS[2],(26,y-10),(32,y-24),(38,y-10),(32,y-3),edge=INK)
    p.jewel(32,y-13,4,IRIS);p.jewel(32,y+9,6,CORAL)
