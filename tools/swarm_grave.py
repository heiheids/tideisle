"""墓城。骷髅与君王共用颅骨结构，褪色织物与蓝绿魂火贯穿整组。"""
from swarm_art import INK, BONE, BRASS, TIDE, PLUM, GLOW, SIDES

MOSS = ('#283e46','#437065','#88aa72','#ccce8b')


def skull(p,x,y,royal=False):
    p.shell(x,y,12,10,BONE)
    p.poly(BONE[1],(x-9,y+3),(x+9,y+3),(x+7,y+7),(x+6,y+11),(x-6,y+11),(x-7,y+7))
    p.poly(BONE[3],(x-8,y+2),(x+7,y+2),(x+5,y+8),(x-6,y+8))
    p.line(INK,(x-6,y+8),(x+6,y+8))
    for k in (-4,-1,2,5):
        p.line(BONE[0],(x+k,y+7),(x+k,y+10))
    for s in SIDES:
        a=x+s*5
        p.oval(a,y+1,4,4,BONE[0]);p.oval(a,y+2,4,3,INK)
        p.line(TIDE[2],(a-s,y+2),(a+s,y+1),w=2);p.d.point((a,y+1),GLOW)
        if royal:
            p.line(BONE[3],(x+s*2,y),(x+s*8,y-3),w=2)
    p.poly(INK,(x,y+2),(x-2,y+6),(x+2,y+6))
    p.line(BONE[0],(x-3,y-9),(x,y-6),(x-2,y-5),(x,y-3))


def stride(p,x,y,zombie=False):
    for s in (1,-1):
        i=(p.f+3*(s==1))%6
        a=x+s*5; u=a+(0,3,4,0,-3,-4)[i];v=54-(0,0,1,4,2,0)[i]-(s==1)*2
        knee=(u+2,v-7)
        if zombie:
            p.tube(PLUM,8,(a,y),knee,(u,v-2))
            p.poly(MOSS[1],(u-3,v-6),(u,v-4),(u+2,v-7),(u+3,v-1),(u-2,v))
            p.oval(u+2,v,5,2,BRASS[0],INK)
        else:
            p.tube(BONE,4,(a,y),knee,(u,v-1),(u+5,v-1))
            p.oval(*knee,3,2,BONE[2],BONE[0]);p.line(BONE[3],(u,v-7),(u+2,v-8))


def skeleton(p):
    x=30; y=32+(0,-1,0,1,-1,0)[p.f]
    stride(p,x,40)
    p.tube(BONE,4,(x,y-6),(x,40)); p.shell(x,40,7,3,BONE)
    for j in range(3):
        a=8-j;b=y+j*4-3
        p.tube(BONE,2,(x-a,b),(x,b+3),(x+a,b))
    for s in SIDES:
        a=x+s*9;u=a+s*(8+p.sway*2);v=y+7+s*p.bob
        p.tube(BONE,4,(a,y-4),(a+s*3,y+4),(u,v))
        p.oval(u,v,3,3,BONE[2],BONE[0]);p.line(BONE[3],(u,v-1),(u+4,v-1))
    p.poly(TIDE[1],(22,y-7),(12,y-3+p.bob),(17,y),(10,y+4+p.bob),(24,y+1),edge=INK)
    p.tube(TIDE,4,(21,y-6),(30,y-3),(38,y-5))
    skull(p,32,y-16)


def zombie(p):
    y=32+(0,1,0,-1,-2,-1)[p.f]
    stride(p,28,40,True)
    for s in (1,-1):
        a=29+s*8;u=a+13+s*p.sway;v=y+s*3+s*p.bob
        p.tube(MOSS,6,(a,y-2),(a+5,v),(u,v))
        p.line(MOSS[3],(u-5,v-2),(u+1,v-2))
        for j in range(3):
            p.line(MOSS[2],(u,v-2+j*2),(u+5-j,v-2+j*2),(u+6-j,v+j*2),w=2)
        if s>0:
            p.poly(PLUM[0],(21,y-9),(38,y-8),(36,y+3),(39,y+12),(31,y+9),(28,y+13),(23,y+10),(16,y+13),(18,y-4),edge=INK)
            p.poly(PLUM[1],(21,y-6),(29,y-4),(27,y+7),(20,y+9))
            p.line(PLUM[2],(23,y-6),(29,y-1),(27,y+3))
            p.line(BRASS[2],(32,y-5),(33,y+6)); p.oval(30,y+3,1,1,BRASS[3])
            p.line(BONE[1],(19,y+4),(24,y+6)); p.line(BONE[1],(20,y+6),(23,y+3))
    p.shell(33,y-15,13,11,MOSS)
    p.poly(MOSS[2],(24,y-15),(45,y-16),(44,y-6),(39,y-3),(29,y-5))
    p.poly('#353044',(22,y-11),(17,y-16),(20,y-17),(17,y-24),(25,y-23),(23,y-27),(39,y-26),(46,y-21),(40,y-20),(37,y-17),(35,y-20),(28,y-20),(26,y-15),edge=INK)
    p.line('#58506b',(21,y-22),(26,y-21),(31,y-24),(39,y-23),w=2)
    p.oval(31,y-14,5,4,INK);p.oval(31,y-14,4,3,BONE[3]);p.oval(33,y-14,1,2,INK)
    p.oval(42,y-14,3,3,INK);p.oval(42,y-14,2,2,BRASS[2]);p.d.point((43,y-14),INK)
    p.line(INK,(31,y-8),(36,y-9),(43,y-7),w=2); p.line(BONE[3],(36,y-9),(36,y-6),w=2)
    p.line(MOSS[0],(24,y-13),(28,y-7));p.line(MOSS[0],(24,y-8),(27,y-11))


def flame(p,x,y,k):
    for s in SIDES:
        p.poly(TIDE[1],(x,y+k),(x+s*k,y+2),(x+s*(k-1),y-k),(x+s*3,y-k//2),(x+p.sway,y-k-6),(x,y-5))
    p.oval(x,y+1,k-1,k-2,TIDE[2]);p.oval(x,y+2,k//2,k//2,TIDE[3]);p.line(GLOW,(x,y-3),(x,y+3),w=2)


def wisp(p):
    x=32;y=32+p.bob
    for s in SIDES:
        a=x+s*13
        p.poly(TIDE[1],(x,y+6),(a+s*6,y-3),(a+s*4,y+9),(a+8*p.sway//3,y+18),(x+s*9,y+14),(x+p.sway,y+23))
        p.line(TIDE[2],(a,y+3),(a-s*3,y+13),(x+s*4,y+16),w=2)
    flame(p,x,y-7,11)
    p.shell(x,y,15,14,('#162138','#20435a','#246474','#39a697'))
    p.oval(x,y,11,10,INK,TIDE[2])
    for s in SIDES:
        p.oval(x+s*5,y+1,2,4,TIDE[2]);p.line(GLOW,(x+s*5,y-1),(x+s*5,y+2))
        p.tube(BRASS,3,(x+s*9,y-10),(x+s*13,y),(x+s*9,y+10))
    p.shell(x,y-12,11,4,BRASS);p.shell(x,y+12,10,3,BRASS)
    p.jewel(x,y+13,3);p.jewel(x,y-11,3)


def king(p):
    x=32; y=20+p.bob//2
    # 破损的王袍与魂灯独立摇晃。
    for s in SIDES:
        a=x+s*15
        p.poly(PLUM[0],(x,y+4),(a,y+3),(a+s*4,y+23),(x+s*22+p.sway,y+34),(a,y+31),(a-s*2,y+37),(x+s*5,y+34),(x,y+39),edge=INK)
        p.poly(PLUM[1],(x+s*8,y+8),(a,y+12),(a+s*3,y+30),(a-s*4,y+26),(x+s*6,y+34))
        p.line(PLUM[2],(x+s*10,y+14),(a,y+28),(a-s*4,y+25),(a-s*2,y+33))
        p.poly(INK,(x,y+12),(x+s*12,y+8),(x+s*6,y+29),(x,y+36))
        p.line(BRASS[2],(a,y+5),(x+s*7,y+24),(x,y+35),w=2)
        for i in range(3):
            p.line(BONE[1],(x,y+20+i*3),(x+s*(7-i),y+16+i*3),w=2)
        b=y+17+s*p.bob;u=x+s*23
        p.tube(BONE,5,(a,y+6),(a+s*5,y+19),(u,b))
        p.poly(BRASS[1],(x,y+6),(x+s*11,y-2),(x+s*22,y-7),(x+s*20,y+6),(x+s*10,y+14),edge=INK)
        p.line(BRASS[3],(x+s*21,y-5),(x+s*17,y+4),(x+s*8,y+10),w=2)
        p.jewel(a,y+4,3)
        flame(p,u,b,6)
        p.line(BRASS[2],(u-6,b+2),(u-4,b+6),(u+4,b+6),(u+6,b+2),w=2)
        for j in (-3,0,3):p.oval(u+j,b+6,1,2,BONE[2],BONE[0])
    skull(p,x,y,True)
    p.jewel(x,y+15,5)
    p.poly(BRASS[1],(20,y-4),(18,y-15),(26,y-11),(32,y-17),(38,y-11),(46,y-15),(44,y-4),(32,y-2),edge=INK)
    p.line(BRASS[3],(20,y-13),(25,y-8),(32,y-15),(39,y-8),(44,y-13),w=2)
    p.line(BRASS[2],(21,y-6),(32,y-4),(43,y-6),w=2);p.jewel(32,y-9,4)
