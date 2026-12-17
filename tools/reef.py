"""150–173 珊瑚礁鱼；用躯干蒙版分离色带、眼斑与鳍缘。"""
from fish_art import Fish, atlas, dot, eye, INK, WHITE, GOLD, AQUA

SPEC = [
    ('9f3020 ff7818 ff8322 ffaf35',8,'round'),('681730 c22b3a a92139 ff5450',9,'round'),
    ('102d8d 2060ff ffd41b 3a7efa',10,'notch'),('e28714 ffe31c ffd018 fff767',12,'fork'),
    ('564a34 fff9de 29263b fff4bf',13,'fork'),('c07b25 fffce3 ffbb20 ffe292',11,'fan'),
    ('b48429 ffdf6a fff3be fff5ce',11,'round'),('ca6b20 fffbde ed9232 fff5d0',10,'fan'),
    ('153382 2357af ffd52e 2284df',10,'round'),('144876 27a8c3 ffd332 4ce4c3',11,'round'),
    ('161e99 244adc ffcb20 367aff',9,'round'),('422482 6a38aa 80c633 9158bb',6,'round'),
    ('185e62 3aba9c 207b89 7ae4ac',11,'round'),('1e7966 6bddad 8dde61 b2f476',6,'notch'),
    ('1a645c 48b684 33978f 8bd78f',9,'notch'),('a52428 ee5339 f5683d ff9270',8,'fan'),
    ('57533d aba477 bb8649 e6c087',8,'round'),('34283a 765536 cca342 cfa752',10,'round'),
    ('651f28 b1402c e97243 f9bb87',9,'round'),('2a6392 c1efea 355e9d e4fff3',9,'crescent'),
    ('251827 52333d fed596 895545',0,None),('ad6924 f6c629 e58124 ffe486',8,'fan'),
    ('96673b e9cb9e 659194 fff2cc',10,'notch'),('17345c 316597 6dd5d8 69aaca',0,None),
]


def ray(f):
    d = f.d
    d.line([(24,28),(26,37),(31,42),(41,45)],f.fin)
    for s in (-1,1):
        def p(x,y):return 24+s*x,y
        d.polygon([p(0,5),p(4,6),p(7,11),p(15,14),p(21,14),p(17,19),p(4,32),p(0,31)],f.side)
        d.polygon([p(0,7),p(7,14),p(19,15),p(6,19),p(2,30),p(0,31)],f.back)
        d.line([p(0,5),p(4,6),p(7,11),p(15,14),p(21,14)],f.fin)
        for x in range(2,17,3):
            for y in range(12+x//4,29-x,4):d.point(p(x,y+x%2),WHITE)
        eye(d,*p(4,10),1,AQUA)
    d.line((24,11,24,25),f.lit)
    return f.finish()


def draw(i):
    palette,h,tail = SPEC[i]
    f = Fish(150+i,palette)
    d = f.d
    if i==23:return ray(f)
    if i==20:
        def rings(a):
            for x in range(10,45,5):a.line((x,8,x+3,36),f.fin,2)
        f.body([(3,20,26),(7,17,29),(12,19,32),(18,26,36),(22,26,35),(30,13,20),(35,11,17),(40,16,20),(45,28,28)],0,rings)
        f.face(7,21,24,jaw=7)
        return f.finish(.13)
    deep = 2<=i<=10 or i in (19,22)
    f.tail(tail,h=9 if deep else 6)
    if i==18:
        for x in range(8,39,5):
            f.fan([(14,21),(x,4+abs(20-x)//3),(x+1,13),(23,21)],'#ed814b')
            d.line((16,27,x,43-abs(21-x)//3),WHITE)
    elif i==21:
        f.fan([(7,21),(4,10),(13,19)],GOLD)
        f.fan([(25,27),(34,36),(31,27)],GOLD)
        f.fan([(27,19),(30,11),(34,18)],GOLD)
    else:
        for s in (-1,1):
            if s==1 and not deep:
                f.fan([(20,28),(26,29+h),(32,28)])
                continue
            tip = 32 if i in (8,9,10) else 26
            y = 24+s*(h+4)
            f.fan([(10,22),(18,y),(tip,y+s),(33,24+s*6),(34,24)],rays=3)
        if i in (4,5):
            d.line([(17,14),(20,6),(25,3),(34,3),(41,7),(44,11)],WHITE if i==4 else GOLD,2)
    g = 14 if i in (7,12,14,15,16,17,18) else 11
    nose = 26 if i in (3,4,5,6,7) else 23
    profile = [(3,nose-1,nose+2),(10,27-h,21+h),(17,24-h,24+h),(24,24-h,24+h),(30,27-h,21+h),(36,21,27)]
    if i in (3,4,5,6,7):profile.insert(1,(8 if i!=7 else 9,23,28))
    if i==12:profile[1:2]=[(5,21,29),(6,15,30),(9,11,31),(13,11,33)]
    if i==14:profile[1:2]=[(5,20,28),(7,15,30),(10,14,31)]
    if i==21:profile=[(3,26,29),(9,16,31),(27,16,32),(32,20,28),(36,22,26)]
    if i==22:
        f.fan([(12,16),(13,6),(16,14)],f.back)
        profile=[(3,23,25),(12,16,31),(18,14,34),(26,15,32),(34,21,27),(36,22,26)]
    def pattern(a):
        def stripe(x,w,col,lean=3):a.line((x,11,x+lean,37),col,w)
        if i in (0,1,7,18):
            for x in ([10,19,29] if i<2 else range(8,35,7 if i==7 else 4)):
                w = 6 if i==0 else 5 if i!=18 else 3
                stripe(x,w,INK if i<2 else '#b85023')
                stripe(x,w-2,GOLD if i==7 else WHITE if i!=1 else '#ffe990')
            if i==7:dot(a,28,17,3,INK,WHITE)
        elif i==2:
            a.polygon([(7,21),(15,15),(29,17),(36,22),(24,27),(15,26),(24,21)],INK)
            a.ellipse((17,18,26,22),f.side)
            a.polygon([(29,23),(36,21),(36,27)],GOLD)
        elif i in (4,5,6):
            stripe(7,5,INK,8)
            if i==4:
                stripe(17,6,INK)
                stripe(23,5,GOLD)
                stripe(29,3,INK)
            if i==5:
                for x in range(14,28,4):a.line((x,15,x+5,24,x,32),'#724a38')
            if i!=4:dot(a,27,18,4 if i==5 else 6,INK,WHITE)
        elif i in (8,11,19):
            for j in range(6):
                y = 24+round((j-2.5)*h*.32)
                a.line((10,y+3,24,y,36,y-3),{8:GOLD,11:'#ff843a',19:INK}[i])
            if i==8:stripe(6,6,INK,8)
            if i==19:dot(a,31,24,2,'#ff7a23')
        elif i==9:
            dot(a,14,16,4,INK,AQUA)
            dot(a,14,16,1,AQUA)
            a.arc((11,16,29,32),30,150,GOLD,2)
        elif i==10:
            a.rectangle((0,0,18,47),GOLD)
            a.line((8,14,9,20),f.side,3)
        elif i==13:
            a.rectangle((0,0,12,47),'#246cde')
            stripe(12,7,INK);stripe(12,3,WHITE)
        elif i==22:
            stripe(12,7,INK,14);stripe(10,2,'#289bff',14)
            a.polygon([(19,29),(33,19),(29,32)],INK)
            a.line((3,24,18,19),GOLD,2)
        elif i in (15,16,17,21):
            for x in range(12,34,4):
                for y in range(15,35,4):
                    c = {15:AQUA,16:'#ed6221',17:INK,21:WHITE}[i]
                    dot(a,x+f.rng.randrange(3),y+f.rng.randrange(3),2 if i==17 else 1,c,INK if i==15 else None)
        elif i==12:
            for x in range(16,32,4):
                a.line((x,14,x+2,20,x,25,x+2,31),f.deep)
                a.line((x+1,14,x+3,20,x+1,25,x+3,31),AQUA)
            a.line((7,16,10,14,15,14),AQUA)
            a.line((7,20,13,19,16,17),INK)
            a.line((9,23,13,25,14,28),INK)
            a.line((4,26,7,28,11,28),AQUA)
    f.body(profile,0 if i in (0,1,4,5,6,7,8,13,18) else g,pattern,4 if i in (3,9,12,14,16,22) else 0)
    if not f.gill:f.gill=g+2
    if i==18:
        for x in range(17,37,4):f.fan([(14,24),(x,39-abs(25-x)//2),(x+2,34)],'#d85a3b')
    elif i==12:
        f.pec(9,6,'#3c91b5')
        d.line((3,25,5,26,9,26),'#ffb777',2)
        d.line((32,21,37,23,42,21),AQUA)
    else:f.pec(7,5)
    f.face(12 if i==7 else 9,21,nose+1,2,jaw=7 if i in (12,15,16,17) else 4)
    return f.finish(0 if i in (4,5,18,21) else .16 if deep else .24)


if __name__=='__main__':
    atlas('reef',draw)
