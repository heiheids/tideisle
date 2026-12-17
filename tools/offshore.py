"""174–197 远洋。鲭科小离鳍、旗鱼吻与帆、截尾与歪尾。"""
from fish_art import Fish, atlas, dot, INK, WHITE, GOLD, AQUA

# 体高、背色、侧色、鳍色、腹色
SPEC = [
    (6,'124464 4db4c2 3383ac d6f7ec'),(5,'172e62 4f9dda 4076ae e7f4ff'),
    (6,'165080 6fd7e5 edb337 e8faff'),(5,'352f3a 8d836e 6f6556 f5e7be'),
    (7,'314959 c5ad7a f2af34 fef7d8'),(9,'204962 77a3a3 c7903d ecf5dd'),
    (7,'0e7770 b8db32 ffc928 fffe6f'),(5,'173b90 80c6fc 4581d0 f6ffff'),
    (4,'25465a 93bcca 548bae e6feff'),(6,'15172a 474866 383957 80899f'),
    (7,'13316c 70a7cf 396fa7 e6ebf9'),(7,'1c4277 95bfd9 29538c efffff'),
    (8,'103e78 4eaec2 ffd32b d3f5e4'),(8,'212b58 687dab f59c35 c5d5e6'),
    (10,'12295a 467baa 2c568a e4f1ff'),(5,'183457 709abe 2e648e d4f6ff'),
    (5,'173283 3ec1df 1c4ca5 e2ffff'),(6,'112d76 339bec 2262b3 c5e9ff'),
    (6,'161e32 455b7a 283652 bfcde1'),(5,'0e457d 499bcf 326ca9 d5fcff'),
    (13,'743262 ed805c ff412e ffd3ad'),(11,'425579 8aa9be 567892 d4dfdf'),
    (6,'1a345b 5c89c3 335d91 e0effc'),(5,'463965 8e95bd 625786 f7ebf0'),
]


def draw(i):
    h,palette = SPEC[i]
    f = Fish(174+i,palette)
    d = f.d
    bill = 15<=i<=19
    tuna = 10<=i<=14
    start = 13 if bill else 3
    g = start+(7 if bill else 9)
    if i==23:
        f.fan([(25,23),(37,9),(45,5),(37,16),(30,24),(33,31),(27,28)])
    elif i==21:
        for s in (-1,1):
            f.fan([(19,24),(26,24+s*21),(30,24+s*19),(33,24+s*7)],rays=1)
        f.fan([(26,24),(36,14),(40,30),(34,34)],rays=4)
    elif i==22:
        f.fan([(33,24),(45,13),(40,24),(43,33),(35,27)])
    elif i==7:
        f.fan([(34,24),(43,19),(40,24),(45,35),(35,26)])
    else:
        f.tail('crescent' if bill or tuna else 'fork',h=11 if bill or tuna else 8)
    if i==16:
        f.fan([(18,22),(20,7),(26,4),(33,5),(36,9),(33,21)])
        for x in range(21,36,3):
            d.line((x-3,20,x,7),f.back)
            for y in (10,14):d.point((x,y),AQUA)
    elif i==6:
        f.fan([(5,22),(6,13),(32,17),(35,23)],'#169c95',7)
    elif i not in (7,21):
        x = 21 if bill else 17
        y = 9 if i in (15,17,22,23) else 12 if i==18 else 6 if i==20 else 19-h
        f.fan([(x-5,23),(x,y),(x+1,y+4),(x+6,23)],rays=1)
        if i in (3,4,5,8,9): f.fan([(21,22),(25,10 if i==5 else 15),(32,19),(33,23)],rays=2)
    if bill:
        d.polygon([(2,23),(18,21),(17,25)],f.back)
        d.line((2,23,15,22),f.side)
    if tuna or i in (0,1,9):
        for s in (-1,1):
            base = 24+s*h
            f.fan([(20,24),(31 if i==12 else 25,base+s*(8 if i==12 else 3)),(25,24+s*4)])
            for x in range(28,36,3):
                y = 24+s*(2+(36-x)//2)
                d.polygon([(x-1,y),(x+1,y+s*2),(x+1,y-s)],GOLD if tuna else f.fin)
    elif i!=21:
        f.fan([(19,26),(26,28+h),(32,27)])
    profile = [(start,23,25),(g,26-h,22+h),(g+5,24-h,24+h),
               (28,26-h,22+h),(34,22,26),(36,23,25)]
    if i==6:profile[1:2]=[(4,17,27),(7,16,30),(13,16,31)]
    if i==8:profile.insert(1,(8,22,26))
    if i==20:profile=[(3,23,26),(7,16,32),(14,11,36),(21,11,37),(28,14,34),(35,22,26)]
    if i==21:profile=[(5,22,26),(7,17,31),(12,13,35),(22,12,36),(30,14,34),(35,17,31)]
    if i==23:profile=[(3,23,25),(10,19,29),(16,19,29),(24,21,27),(29,23,25)]
    def pattern(a):
        if i in (0,1,8,19):
            for x in range(g,35,3):
                a.line((x,16,x+1,20,x-1,22,x,24 if i!=19 else 27),WHITE if i==19 else INK)
                if i==0:a.point((x,26),f.back)
        if i in (2,3,4,5,12):
            a.line((7,23,19,24,36,24),INK if i==3 else GOLD,2 if i==3 else 1)
            if i in (4,5):a.line((6,24,15,13),f.back,2)
        if i==10:
            for y in (26,28,30):a.line((13,y,22,y,33,y-2),f.back)
        if i in (6,20,21):
            for x in range(10,33,4):
                for y in range(14,35,4):a.point((x,y+x%3),f.back if i==6 else WHITE)
        if i==17:
            for x in range(21,34,3):a.line((x,18,x+1,24),AQUA)
    f.body(profile,0 if i>=22 else g,pattern,3 if i in (2,4,5,9,11,13,14,20) else 0)
    if i>=22:
        for x in range(10,17,2):d.line((x,22,x-1,26),f.back)
        f.fan([(16,25),(23,37),(22,28),(20,25)])
    elif i==7:
        f.fan([(12,24),(24,7),(34,5),(32,13),(26,20),(18,24)],rays=3)
        for y in (9,12,15):d.line((13,24,33-y//4,y),f.lit)
        f.fan([(12,25),(25,36),(20,27)])
    elif i==11:
        f.fan([(12,24),(33,32),(26,32),(17,28)],'#24437c',1)
    else:f.pec(8 if not bill else 6,7 if i in (18,20) else 4)
    f.face(start+(4 if bill else 6),22,24,3 if i==13 else 2,iris=WHITE if i>=22 else GOLD,jaw=8 if i in (8,15) else 4)
    return f.finish(0 if i in (16,21,23) else .19 if bill else .25)


if __name__=='__main__':
    atlas('offshore',draw)
