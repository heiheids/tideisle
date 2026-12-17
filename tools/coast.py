"""126–149 浅海。鳗形、左右眼比目鱼、长颌鹤鱵与河鲀各自塑形。"""
from fish_art import Fish, atlas, dot, eye, INK, WHITE, GOLD, AQUA

# 背、胁、鳍、腹 / 背高、腹深 / 尾型 / 背鳍高点与终点
SPEC = [
    ('12486d 56b1cb 418eba eaffff',5,5,'fork',20,13,25),
    ('206060 7bcdbb 59b09c f6ffed',4,4,'fork',21,15,25),
    ('243e75 6d9de5 466ca7 e0eeff',6,6,'fork',18,11,24),
    ('284758 88a9ac 517980 eaf7ec',6,6,'notch',16,12,20),
    ('28494e 86b09d 60847c e2f3cc',8,7,'notch',15,9,22),
    ('23243b 626d83 404864 c3cccb',11,9,'notch',14,7,31),
    ('9d2342 ff8472 ea4648 ffe2bd',12,10,'fork',14,6,31),
    ('365381 a8bdc6 ffb917 fffbcf',10,9,'fork',14,7,31),
    ('8c4a25 f4b431 e66920 ffe15a',7,7,'fan',14,10,32),
    ('a07531 ffe183 e49c28 fff2bf',6,6,'round',16,12,32),
    ('4f6e9d b1d7ed 7c9bc3 f8ffff',12,12,'fork',21,3,31),
    ('296780 d9c886 ffb418 fff2b9',10,10,'crescent',20,6,30),
    ('394833 8f9f56 647043 fbf6bd',), ('27385a 6598b5 477caa e2f9ec',),
    ('693626 bf803f e9a94f f6b964',), ('42432a 88793c a79e50 c9ad64',),
    ('2a4659 638793 518193 8ca9ab',),
    ('5f472e c4964c f3b626 ffdc93',6,5,'round',16,10,21),
    ('224755 479591 e48040 98d9bc',5,5,'round',14,7,20),
    ('125e64 20b7ae 31bfa5 f4ffea',4,4,'round',29,15,34),
    ('174662 6fbdba f5b731 f5f7ce',7,6,'fork',15,11,20),
    ('1d2858 588cca 436ba6 d4faff',4,4,'fork',26,15,30),
    ('1f567b 83c6ba f0b451 fffcd6',8,8,'fork',17,9,22),
    ('243744 4e8589 eb5633 fff1bc',11,13,'fan',29,9,33),
]


def eel(f, conger):
    if conger:
        profile = [(3,23,25),(10,18,29),(16,20,31),(22,26,35),(26,25,33),
                   (32,13,20),(36,11,16),(40,13,17),(45,23,23)]
    else:
        profile = [(3,21,25),(8,18,28),(13,19,29),(20,26,35),(25,27,34),
                   (32,16,22),(37,14,18),(41,15,18),(45,21,21)]
    f.body(profile,12)
    f.pec(6,4)
    f.face(8,22,24,jaw=8 if conger else 4)
    if conger:
        for x in range(4,11,3):f.d.polygon([(x,25),(x+1,27),(x+1,25)],WHITE)
        f.d.line([(15,24),(22,30),(26,29),(32,17),(36,13)],AQUA)
    return f.finish(-.12 if conger else .21)


def flat(f, i):
    h = (12,10,15)[i-14]
    f.tail('round',36,24,6)
    profile = [(3,23,26),(8,17,31),(13,26-h,22+h),(20,24-h,24+h),
               (26,26-h,21+h),(33,19,29),(37,22,26)]
    for s in (-1,1):
        for x in range(7,36,2):
            y = 24 + s*round(3+h*(1-abs(x-20)/17))
            c = INK if i==14 and x%6<3 else f.fin
            f.d.line((x,24,x+1,y),c,3)
            f.d.line((x,24,x+1,y),f.deep)
    def mottled(a):
        for _ in range(45):
            x,y = f.rng.randrange(12,35),f.rng.randrange(10,38)
            dot(a,x,y,1 if i!=16 else 0,f.rng.choice([f.back,f.lit]))
        if i==15:
            for x,y in [(14,17),(23,24),(29,19),(18,30)]:dot(a,x,y,2,INK,f.belly)
        a.line([(11,24),(15,21),(19,21),(22,24),(36,24)],f.lit)
    f.body(profile,0,mottled)
    s = 1 if i==14 else -1
    for x,y in [(8,24+s*2),(12,24+s*6)]:eye(f.d,x,y,2)
    f.d.line((3,24,8,24-s*3,12,24-s*3),INK)
    f.fan([(14,24),(21,24-s*4),(21,24-s),(18,24)],rays=1)
    return f.finish(.28)


def draw(i):
    palette,*data = SPEC[i]
    f = Fish(126+i,palette)
    d = f.d
    if i in (12,13):return eel(f,i==13)
    if i in (14,15,16):return flat(f,i)
    top,low,tail,peak,y,end = data
    g = 14 if i in (4,17,18) else 19 if i==19 else 11
    f.tail(tail,h=10 if i in (5,6,7,10,11,20) else 5 if i in (17,18,19,21) else 7)
    if i in (4,5,6,7):
        for x in range(11,23,3):f.fan([(x,18),(x+1,y+abs(15-x)//3),(x+4,17)])
        peak,y = 24,y+4
    f.fan([(peak-4,22),(peak,y),(end,y+3),(end+1,22)],rays=(end-peak)//2)
    if i in (3,4,17,18,20): f.fan([(22,21),(24,14),(31,17),(33,22)],rays=3)
    if i==22:d.line((19,13,27,6,37,5),WHITE)
    if i==21:
        for x in (31,33,35):d.line((x,19,x,29),f.fin)
    if i not in (10,19,21,23):f.fan([(13,26),(17,low+28),(20,26)])
    f.fan([(18 if i in (10,11) else 22,26),(24,low+28),(32,28),(32,26)],rays=2)
    profile = [(3,23,25),(g,26-top,22+low),(18,24-top,24+low),
               (24,25-top,23+low),(31,21,27),(36,22,26)]
    if i in (5,6,7,10,11):profile[1]=(10,25-top,22+low)
    if i in (17,18):profile[1:2]=[(7,18,29),(14,18,29)]
    if i==19:profile[:3]=[(3,24,25),(12,23,25),(16,20,28),(21,20,28)]
    if i==23:profile=[(3,23,26),(7,17,33),(13,13,37),(21,13,38),(27,16,35),(32,21,28),(36,22,26)]
    def pattern(a):
        if i in (0,1,2,19,21):a.line((g,24,36,24),WHITE,2 if i==1 else 1)
        if i in (0,4,6,22):
            for x in range(g+2,32,3):
                a.point((x,21 if i!=6 else 19),AQUA if i==6 else INK)
                if i in (4,6):a.point((x+1,17),AQUA if i==6 else INK)
        if i in (3,8,9):
            for y in range(20,29,3):a.line((g,y,32,y),f.deep if i==3 else f.lit)
        if i in (5,7,17,18):
            for x in range(g+2,33,4):a.line((x,14,x+2,28),f.deep,2)
            if i==18:
                for x in range(11,31,3):a.point((x,22+x%4),AQUA)
        if i==19:dot(a,34,24,2,INK)
        if i in (20,22):dot(a,13,21,2,INK)
        if i==20:a.line((14,22,21,24,35,24),GOLD)
        if i==23:
            a.rectangle((4,25,31,35),f.belly)
            for x,y,r in [(13,16,2),(18,22,4),(25,18,3),(29,23,1),(20,15,1)]:dot(a,x,y,r,INK,WHITE)
    f.body(profile,g,pattern,4 if i in (5,6,7,8,9,22) else 3 if i in (2,10,11,20) else 0)
    if i!=10:f.pec(8,9 if i==18 else 4)
    if i==18:
        for x in (6,11):eye(d,x,18,2)
        d.line((3,24,7,25,11,24),INK)
    else:
        f.face(15 if i==19 else 8,22 if i!=23 else 20,24,2,jaw=12 if i==19 else 8 if i in (1,4) else 4)
    return f.finish(.29 if i not in (10,11,18,23) else .13)


if __name__=='__main__':
    atlas('coast',draw)
