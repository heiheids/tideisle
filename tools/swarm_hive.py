"""虫巢：柔软环节、毒棘、带斑鞘翅、膜翅巢后。"""
from math import sin, cos
from swarm_art import INK, BONE, BRASS, TIDE, RED, PLUM, GLOW, SIDES


def worm(p):
    # 用腹足下缘控制接地，隆起的波峰从尾梢向口器传递。
    for j in range(7):
        a = p.t-j*1.1
        r = 4+j
        x = 7+j*6
        y = 51-r-round((1+sin(a))*2)-max(0,j-3)*4
        if j < 5:
            p.poly(RED[0], (x-2,y+2),(x+1,y+1),(x,52),(x-4,54))
        p.shell(x,y,r,r,RED)
        p.d.arc((x-r+2,y-r+1,x+r-2,y+r-3),120,230,RED[1],2)
        p.line(BONE[1],(x-3,y+3),(x-1,y+5))
        if j>1:
            p.oval(x-4,y,1,1,RED[0]); p.d.point((x-4,y-1),BRASS[3])
    gape = (0,1,3,4,2,0)[p.f]
    p.shell(47,y,12,12,RED)
    p.oval(52,y,8,8+gape,RED[0],INK)
    p.oval(53,y,6,6+gape,INK)
    p.oval(51,y+2,3,3,RED[1]); p.oval(51,y+1,2,2,RED[0])
    for s in SIDES:
        for j in range(3):
            x=47+j*5; b=y+s*(6+gape-(j!=1))
            p.poly(BONE[2],(x-1,b),(x+2,b),(x+1,b-s*(3+j%2)))
            p.line(BONE[3],(x,b),(x+1,b-2*s))
        p.poly(BRASS[1],(44,y+s*6),(49,y+s*13),(57,y+s*14),(51,y+s*10),edge=INK)
    p.oval(41,y-5,3,3,INK); p.oval(41,y-5,2,2,BRASS[2]); p.oval(42,y-5,1,1,INK)
    p.d.point((40,y-6),GLOW)


def grub(p):
    moss = ('#28404a','#437759','#8dbd59','#d4e78b')
    for j,ramp in enumerate([PLUM,TIDE,moss,BRASS,RED]):
        x=8+7*j; phase=p.t-j*1.2
        y=44-round((1+sin(phase))*3)-max(0,j-3)*3
        u=max(5,x-4+round(2*cos(phase)))
        p.tube(PLUM,3,(x,y+3),(u,53-max(0,43-y)//2),(u+2,53-max(0,43-y)//2))
        for i in range(2):
            a=x-5+i*5
            p.poly(PLUM[1],(x-5,y),(a,y-12-i*4),(x+2,y-2),edge=INK)
            p.line(BRASS[3],(a,y-12-i*4),(a+2,y-9-i*4))
        p.shell(x,y,6+j,7+j,ramp)
        p.oval(x-2,y,3,3,INK); p.oval(x-2,y,2,2,BRASS[3]); p.oval(x-2,y,1,1,PLUM[1])
    y=31+p.bob
    for s in SIDES:
        a=47+s*(9+p.sway)
        p.tube(PLUM,2,(46,y-5),(47+s*5,y-15),(a,y-18))
        p.shell(a,y-18,3,3,moss)
    p.shell(47,y,12,11,PLUM)
    p.poly(moss[2],(37,y-6),(45,y-10),(54,y-8),(46,y-6),(41,y-2))
    p.oval(48,y,6,5,INK);p.oval(49,y-1,4,3,moss[2]);p.oval(50,y-1,2,3,INK)
    p.oval(48,y-3,1,1,GLOW)
    for x in (47,54):
        p.poly(BONE[2],(x-2,y+6),(x+3,y+5),(x,y+11),edge=INK)


def beetle(p):
    y=32+p.bob//2
    for s in SIDES:
        for i in range(3):
            a=p.t+i*2+s*1.6
            u=32+s*(21+round(2*cos(a)));v=24+i*14+round(3*sin(a))
            p.tube(BRASS,4,(32+s*10,y+i*3),(u-s*2,21+i*9),(u,v),(u+s*2,v+2))
        tip=32+s*(21+p.sway)
        p.tube(BRASS,2,(32+s*4,y+8),(32+s*17,y),(tip,y-11))
        p.shell(tip,y-11,3,4,BRASS)
    p.shell(32,y-3,18,17,BRASS)
    for s in SIDES:
        for i in range(2):
            x=32+s*(4+i*5)
            p.line(BRASS[1],(x,y-15+i*2),(x+s*3,y-8),(x+s*4,y+2))
        p.poly(RED[0],(32+s*4,y-9),(32+s*11,y-11),(32+s*15,y-3),(32+s*9,y-6))
        p.oval(32+s*9,y-2,2,2,BRASS[3])
        p.line(BRASS[3],(32+s*3,y-17),(32+s*9,y-15),w=2)
        a=32+s*8
        p.poly(PLUM[0],(a-s*4,y+11),(a+s*4,y+10),(a+s*2,y+20),(a-s*4,y+24),(a,y+17),edge=INK)
    p.line(INK,(32,y-19),(32,y+4),w=2)
    p.shell(32,y+8,13,9,('#25223f','#393051','#554164','#957277'))
    for s in SIDES:
        p.oval(32+s*7,y+9,3,3,INK);p.oval(32+s*7,y+9,2,2,BRASS[3])
    p.poly(BRASS[1],(28,y+8),(32,y-6),(36,y+8),(32,y+12),edge=INK)
    p.line(BRASS[3],(32,y-3),(31,y+7))


def queen(p):
    y=27+p.bob//2
    # 先画四面脉翅和三对错拍节肢，头胸甲覆盖翅根。
    for s in SIDES:
        for i in (1,0):
            tip=(32+s*(28-i*2), 9+p.sway*3+i*20)
            root=(32+s*6,y+9)
            mid=(32+s*21,tip[1]+5)
            p.poly(PLUM[2],root,(32+s*13,tip[1]+4),tip,(tip[0]-s,tip[1]+13),(32+s*19,y+12), edge=INK)
            p.poly(PLUM[3],root,mid,tip,(tip[0]-s*4,tip[1]+11))
            p.line(BONE[2],root,mid,tip)
            p.line(PLUM[1],root,(tip[0]-s*3,tip[1]+11),mid)
        for i in range(3):
            u=32+s*(23-i*4);v=y+2+i*6+round(2*sin(p.t+i+s))
            p.tube(BRASS,3,(32+s*5,y+7+i*3),(u,v),(u+s*3,v+9))
            p.poly(BONE[1],(u+s*2,v+6),(u+s*4,v+9),(u-s,v+15))
            p.oval(u,v,2,2,BRASS[3],BRASS[0])
    for i in range(4):
        x=32+round((3-i)*sin(p.t+i*.5));b=y+25-i*5
        p.shell(x,b,6+i*2,5,RED)
        p.line(BRASS[2],(x-4-i,b),(x,b+2),(x+4+i,b),w=2)
    p.shell(32,y+6,13,10,PLUM);p.jewel(32,y+10,5,BRASS)
    p.shell(32,y-4,15,12,('#3b1f3b','#73294b','#a53c5e','#eb826a'))
    for s in SIDES:
        x=32+s*9
        p.oval(x,y-3,5,5,INK); p.oval(x,y-3,4,4,BRASS[2]);p.oval(x,y-3,1,3,INK)
        p.line(BRASS[3],(x-3,y-5),(x-1,y-6),(x+1,y-6));p.d.point((x-1,y-4),GLOW)
        u=x+s*(5+p.sway//2)
        p.poly(BONE[1],(x-s*3,y+1),(u,y+1),(u-s,y+8),(x-s*6,y+13),(x,y+6),edge=INK)
        p.line(BONE[3],(u-s,y+2),(u-s*2,y+7),(x-s*4,y+11),w=2)
        p.poly(BRASS[1],(32,y-9),(32+s*5,y-18),(x,y-14),(x+s*6,y-20),(x+s*5,y-11),(32,y-6),edge=INK)
        p.line(BRASS[3],(x+s*5,y-18),(x+s*3,y-12),(32,y-8),w=2)
    p.oval(32,y+4,6,4,INK)
    for j in (-3,0,3):
        p.poly(BONE[2],(31+j,y+2),(33+j,y+2),(32+j,y+5))
    p.line(RED[2],(30,y+7),(32,y+6),(34,y+7))
    p.poly(BRASS[2],(27,y-12),(32,y-22),(37,y-12),(32,y-5),edge=INK)
    p.jewel(32,y-10,4)
