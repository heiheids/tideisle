"""潮生岛 0.4：食材、料理、鱼类和三阶段作物的像素图集。
在任意目录以 python -B art/items4.py 执行；仅依赖 Pillow 和原版物品图集。
"""
from math import sin, pi
from pathlib import Path
from random import Random
from PIL import Image, ImageDraw
from items import canvas, outline, spark, ramp, INK, WHITE, gold, copper, iron, alloy, bark, leaves

ROOT = Path(__file__).resolve().parents[1] / 'assets'
red, plum, cream, rice, orange, green, blue, soil = map(ramp, (
    '701c38 a32b48 de3947 ff7764 ffc09a', '3e225a 763477 b355b4 de83d1 ffcdfa',
    '885136 be7541 e7a660 ffd693 fff3c4', '645679 9996ae cac8cf f5ebd8 fffef0',
    '873036 bc4623 ee6d22 ffad32 fff180', '133b43 176246 35853c 6db330 bbe445 f1fa9a',
    '173354 21647a 3295a3 60d1cc bbfff4', '422333 703331 9d5132 c67842 ec9f56 ffc074'))


def ball(d,x,y,w,h,c,border=INK):
    """由暗部、反光、亮部组成的小椭圆；也用于鱼眼、果实与陶碗。"""
    d.ellipse((x-w,y-h,x+w,y+h), c[1], border)
    d.ellipse((x-w+1,y-h+1,x+w-1,y+max(h//2,1)), c[2])
    d.ellipse((x-w+1,y-h+1,x+w//2,y), c[3])
    d.line((x-w//2,y-h+1,x,y-h+1), c[4])


def blade(d,x,y,w,h,c=green,wide=2):
    """从根部指向叶尖，叶脉朝光。"""
    a,b=x+w//2,y-h//2
    d.polygon([(x,y),(a-wide,b-1),(x+w,y-h),(a+wide,b+1)], c[1], c[0])
    d.line((x,y-1,a,b-1,x+w,y-h), c[3]); d.line((a,b-1,x+w,y-h), c[4])


def farm(kind,stage):
    """同一作物在三帧的位置和土纹完全一致，根点 (48,93)。"""
    im=canvas(96,96); d=ImageDraw.Draw(im)
    rng=Random(61+kind)
    d.rectangle((24,50,71,92),soil[1]); d.rectangle((24,50,71,89),soil[3])
    for j in range(4):
        t=51+10*j
        d.rectangle((25,t,70,t+7), soil[2] if kind else blue[2])
        d.line((24,t+8,71,t+8), soil[1]); d.line((25,t-1,70,t-1),soil[4])
        for _ in range(34):
            x,y=rng.randint(26,69),rng.randint(t,t+6)
            d.line((x-1,y,x,y), rng.choice(soil[1:4] if kind else blue[1:4]))
    for x in [24,70]:
        d.line((x,50,x,90),soil[4]); d.line((x+1,51,x+1,90),soil[1])
        for y in (51,87):d.point((x,y),soil[-1])
    plots=4 if kind in (1,3) else 5
    for row in range(4):
        for col in range(plots):
            x=round(26+(col+.5)*43/plots)+rng.randint(-1,1)
            y=56+row*10+rng.randint(-1,1)
            k=rng.choice([-1,1]); delta=rng.randint(0,2)
            d.ellipse((x-4,y-1,x+4,y+1), soil[1] if kind else blue[1])
            if kind==0: # 浅水稻田，成熟后弯下稻穗。
                h=[5,10,14][stage]+delta
                for i in [-4,0,4]:blade(d,x,y,i,h-abs(i)//2,green if stage<2 else leaves,1)
                d.line((x-3,y+1,x-1,y+1),blue[4])
                if stage==2:
                    d.line((x,y-3,x,y-h,x+2*k,y-h-1,x+4*k,y-h+3),gold[1],2)
                    for n in range(5):
                        a=x+k*min(4,n+1); b=y-h-1+n
                        d.line((a-1,b,a+1,b),gold[2]); d.point((a-1,b),gold[4] if n%2 else gold[3])
            elif kind==1: # 马铃薯开紫花并在垄边露出薯块。
                h=stage*3+4+delta
                d.line((x,y,x,y-h),green[1],2)
                for i in range(1+stage):
                    for s in [-1,1]:
                        a=x+s*(3 if i==0 else 2); b=y-h+2*i
                        d.ellipse((a-2,b-2,a+2,b+2),green[2+i%2],green[0]); d.line((a-1,b-1,a,b-1),green[4])
                if stage==1 or (stage==2 and k==1):
                    d.line((x-1,y-h,x+1,y-h),plum[3]); d.line((x,y-h-1,x,y-h+1),plum[4]); d.point((x,y-h),gold[3])
                if stage==2:
                    ball(d,x-1,y-1,3,2,cream,soil[1]); d.point((x,y-1),soil[2])
            elif kind==2: # 胡萝卜的羽状叶与橙色根肩。
                h=4+3*stage+delta
                for i in (-3,0,3):
                    a=x+i; b=y-h+abs(i)//2
                    d.line((x,y-1,a,b),green[1],2); d.line((x,y-1,a,b),green[4]);
                    for n in range(stage+1):
                        d.line((a-1,b+n*2,a+1,b+n*2),green[2]); d.point((a-1,b+n*2),green[4])
                if stage==2:
                    d.ellipse((x-3,y-4,x+3,y+1),orange[2],orange[0]); d.line((x-1,y-3,x+1,y-3),orange[3]); d.point((x-1,y-2),orange[4]); d.line((x-2,y+1,x+2,y+1),soil[3])
            else: # 玉米随生长抽高，穗上金须、两侧折叶。
                h=[6,13,22][stage]+delta
                d.line((x,y,x,y-h),green[0],3); d.line((x,y-1,x,y-h),green[3])
                for i in range(1+stage):
                    for s in [-1,1]:blade(d,x,y-1-i*5,s*(5-i),4+i,green,2)
                if stage==2:
                    d.line((x-2,y-h-2,x,y-h,x+1,y-h-3),gold[3]); a=x+2*k
                    ball(d,a,y-10,2,5,gold,green[0]); d.point((a,y-9),gold[4]); d.point((a+1,y-11),gold[4]);blade(d,x,y-4,k*5,6)
    return outline(im,soil[0])


def rod(i):
    im=canvas(); d=ImageDraw.Draw(im); c=[copper,iron,alloy][i]
    # 收线轮、缠线把手、不同颜色的鱼漂。
    d.line((25,5,26,21),rice[2]); d.line((26,21,26,26,24,28,22,26),iron[4]); d.point((22,25),iron[3]);
    d.ellipse((24,17,28,23),WHITE,c[0]); d.rectangle((25,18,27,20),[red,blue,plum][i][2]);
    pts=[(5,26),(11,18),(17,10),(22,6),(26,5)]
    d.line(pts,c[0],4); d.line(pts,c[2],2); d.line([(x,y-1) for x,y in pts],c[4]);
    for x,y in [(14,14),(19,8),(24,5)]:d.line((x-1,y-1,x+1,y+1),gold[3]);
    d.line((5,26,10,19),bark[0],5); d.line((5,26,10,19),bark[2],3)
    for x,y in [(4,26),(6,23),(8,20)]:d.line((x-1,y-1,x+1,y+1),gold[4]);
    ball(d,14,21,4,4,c); d.ellipse((12,19,16,23),c[1],c[4]); d.line((14,21,18,24),gold[2],2); d.point((14,21),WHITE)
    if i==2:spark(d,14,7,alloy[4]);spark(d,21,15,alloy[3])
    return outline(im)


def harvest(i):
    im=canvas(); d=ImageDraw.Draw(im)
    if i==0: # 米袋
        d.polygon((9,8,13,4,18,6,24,5,22,12,27,23,24,27,7,27,5,23),cream[1]);
        d.ellipse((5,10,24,25),cream[2]); d.ellipse((6,10,17,22),cream[3]);
        ball(d,15,11,10,5,cream); d.ellipse((6,5,24,13),rice[3],rice[0]);
        for x,y in [(8,9),(11,11),(15,7),(16,10),(19,11),(20,8)]:d.line((x,y,x+1,y-1),rice[1]);d.point((x+1,y),WHITE)
        d.line((7,15,14,18,23,15),bark[1],2); d.polygon((13,17,9,21,15,20,20,22,17,17),red[2]);d.line((12,17,16,17),red[3]);
    elif i==1:
        for x,y,r in [(18,12,9),(10,18,7),(20,20,8)]:
            ball(d,x,y,r,r-2,cream,bark[0]);
            for a,b in [(-3,-1),(3,-2),(1,2)]:d.line((x+a,y+b,x+a+1,y+b),cream[1]);d.point((x+a,y+b+1),cream[4])
    elif i==2:
        for w,h in [(1,10),(7,8),(10,3)]:blade(d,18,13,w,h,green,3)
        d.polygon((4,28,9,16,14,10,18,10,22,14,21,18,14,23),orange[1]);d.polygon((4,27,9,16,14,10,18,11,20,14,10,24),orange[2]); d.line((7,24,11,16,16,12),orange[3],2); d.line((12,15,16,12),orange[4]);
        for x,y in [(14,12),(11,16),(15,19),(8,21)]:d.line((x,y,x+2,y+2),orange[1]);
    elif i==3:
        d.line((10,21,21,9),gold[0],12)
        for a in range(7):
            for b in range(4):
                x,y=17-a*2+b*2,6+a*2+b*2
                d.rectangle((x,y,x+2,y+2),gold[2+(b<3)]);d.line((x,y,x+1,y),gold[4 if b<2 else 3]);
        for pts in [(7,26,3,17,7,10,9,20,13,24),(6,27,11,20,20,18,26,14,23,20,16,25)]:d.polygon(pts,green[2],green[0]);
        d.line((5,14,6,20,8,24),green[4]);d.line((9,24,14,21,21,19),green[4]);
    elif i==4:
        blade(d,17,14,-9,9,green,4);blade(d,16,14,10,10,green,5)
        for x,y in [(11,15),(21,16),(15,22)]:
            ball(d,x,y,6,5,red);d.line((x-2,y-4,x+1,y-4),green[2]);d.point((x,y-3),green[1]);d.point((x-3,y-1),WHITE)
    elif i==5:
        for x,y in [(7,23),(10,26)]:ball(d,x,y,3,3,rice)
        d.line((8,24,17,14),rice[3],5);d.line((10,24,17,16),rice[1],2)
        ball(d,18,14,10,9,red);d.line((10,14,14,18,18,19,21,23),cream[4],2);ball(d,22,11,5,5,red,cream[4]);d.ellipse((20,9,24,13),rice[3],rice[1]);d.point((22,11),cream[1]);
    else:
        ball(d,15,17,11,11,alloy);d.ellipse((6,7,24,25),blue[3],alloy[2]);d.ellipse((6,7,22,21),blue[4]);d.ellipse((9,8,20,17),rice[4]);
        d.arc((8,10,23,24),0,100,plum[4],2);d.arc((5,6,25,26),30,150,gold[3]);spark(d,24,6);spark(d,6,21,blue[4]);spark(d,18,17,WHITE)
    return outline(im)


def field_icon(frame,produce):
    im=canvas(); cropped=frame.crop(frame.getbbox());
    im.alpha_composite(cropped.resize((23,23),Image.Resampling.NEAREST),(2,3));
    small=produce.resize((21,21),Image.Resampling.NEAREST);im.alpha_composite(outline(small),(10,10));return im


def meal(i):
    """料理顺序与 food::recipes 一致。为小工具栏保留主食轮廓，而非只换碗的颜色。"""
    im=canvas(); d=ImageDraw.Draw(im)
    def garnish(seed,count=9,colors=(green[2],orange[2],gold[4])):
        rng=Random(seed)
        for _ in range(count):
            x=rng.randint(9,22);y=rng.randint(12,17)
            d.line((x,y,x+1,y),rng.choice(colors));d.point((x,y-1),WHITE)
    def plate():
        ball(d,15,19,13,7,blue);d.ellipse((3,12,27,23),rice[3],blue[1]);d.ellipse((6,14,24,21),rice[2],rice[4]);
    def bowl(c,rim):
        d.rectangle((10,23,20,27),rim[1]);d.line((11,26,19,26),rim[3]);
        ball(d,15,16,12,10,rim);d.ellipse((3,9,27,21),rim[4],rim[0]);d.ellipse((5,11,25,19),c[3],c[1]);d.arc((7,13,22,19),0,170,c[2]);
        d.line((5,20,11,23,19,23,25,20),rim[4]);
        for x in (11,19):d.line((x,8,x+1,6,x,4),rice[3]);
    def grill():
        for x in (11,15,19):
            d.line((x,12,x+2,16),bark[1],2);d.line((x,12,x+2,16),gold[3]);
    if i==0: # 烤鱼
        plate(); d.polygon((17,14,26,7,25,14,28,19,19,16),orange[2],bark[1]);
        ball(d,13,15,9,5,copper);d.ellipse((6,13,9,16),INK);d.point((7,14),WHITE);grill(); blade(d,12,21,10,-1)
    elif i==1:
        d.line((4,28,27,5),bark[1],3);d.line((3,28,27,4),cream[4]);
        for x,y,c in [(9,22,copper),(12,19,green),(15,16,red),(19,12,gold),(22,9,copper)]:
            d.polygon((x-6,y-2,x-2,y-6,x+6,y+2,x+2,y+6),c[2],INK);d.line((x-4,y-2,x-2,y-4,x+4,y+2),c[3],2);d.point((x-2,y-4),WHITE)
    elif i==2:
        ball(d,15,16,12,8,bark);d.ellipse((4,7,25,20),cream[2],bark[1]);d.arc((4,7,25,20),180,310,cream[4]);
        for x in (9,14,19):d.line((x,10,x+2,11,x+4,16),bark[2],3);d.line((x,10,x+2,11,x+4,16),cream[4]);
    elif i==3:
        bowl(rice,blue);ball(d,15,12,10,6,rice,rice[1]);garnish(i,10,(rice[2],));d.ellipse((11,7,18,12),red[2],red[1]);d.line((13,8,15,8),red[4]);
    elif i==4:
        plate();ball(d,15,15,10,7,bark);d.polygon((6,15,13,9,16,12,23,12,17,17,12,18),cream[4],cream[1]);d.rectangle((13,10,18,14),gold[3],gold[1]);d.line((13,10,16,10),gold[4]);blade(d,12,19,9,1)
    elif i==5:
        d.line((4,28,11,20),bark[3],3);d.line((9,21,22,8),bark[0],12)
        for a in range(8):
            for b in range(4):
                x,y=18-a*2+b*2,4+a*2+b*2; t=2 if (a+b*2)%5 else 0
                d.rectangle((x,y,x+2,y+2),gold[t]); d.line((x,y,x+1,y),gold[t+2]);
    elif i in (6,7,8):
        c=orange if i==6 else plum if i==7 else red
        if i==8:
            d.rounded_rectangle((6,10,25,27),4,c[1],rice[2]);d.rounded_rectangle((8,11,22,24),3,c[2]);d.rectangle((6,6,25,10),gold[2],bark[1]);d.line((7,7,24,7),gold[4]);
            d.rectangle((7,14,24,22),cream[4],cream[1]);ball(d,15,18,4,3,red);blade(d,16,17,5,4)
        else:
            d.polygon((6,10,25,10,22,27,9,27),rice[2],blue[0]);d.polygon((8,12,23,12,21,25,10,25),c[2]);d.line((10,14,11,23),c[4],2);d.ellipse((6,7,25,14),c[3],rice[4]);
            d.line((16,12,19,4,24,4),blue[1],3);d.line((16,12,19,4,24,4),blue[4]);ball(d,9,10,5,5,c);blade(d,10,9,-2,6)
    elif i in (9,10,11,12,17,18):
        soup,rim={9:(gold,green),10:(rice,red),11:(cream,plum),12:(blue,iron),17:(bark,orange),18:(orange,blue)}[i]
        bowl(soup,rim)
        if i==11:ball(d,15,13,9,5,cream,cream[1]);ball(d,13,10,5,3,cream,cream[2]);garnish(i,5)
        elif i==12:
            d.polygon((15,15,23,7,22,12,25,15),blue[2],blue[0]);ball(d,12,14,6,3,blue);d.point((9,13),INK);d.line((13,17,18,17),green[3]);
        elif i>=17:
            for x,y,c in [(10,14,copper),(15,16,cream if i==17 else orange),(19,13,copper)]:
                d.rectangle((x-3,y-3,x+3,y+2),c[2],bark[1]);d.line((x-2,y-2,x+2,y-2),c[4]);
            garnish(i,4,(green[4],));
        else:garnish(i,16,(gold[2],gold[4],green[2]) if i==9 else (rice[2],rice[4],green[3]))
    elif i==13:
        d.polygon((5,23,6,17,12,6,18,6,26,18,26,23,22,26,8,25),rice[2],rice[0]);d.polygon((6,22,8,15,13,7,18,7,23,19,22,22),rice[4]);d.rectangle((11,16,20,25),green[0]);d.line((12,17,19,17),green[2]);ball(d,16,13,4,3,red);d.line((15,12,16,13),cream[4]);
    elif i in (14,19):
        ball(d,15,17,12,9,bark);d.ellipse((3,7,27,21),cream[3],cream[0]);d.ellipse((5,9,25,19),red[1] if i==19 else orange[2],bark[1]);
        for a in range(8,23,5):
            d.line((a,11,a+2,17),cream[3],2);d.line((a,17,a+2,11),cream[4]);
        if i==19:ball(d,16,9,4,3,red);blade(d,16,8,6,5)
        else:d.polygon((8,14,12,11,18,13,22,11,21,15,16,16,12,16),cream[4],bark[1]);d.point((11,14),INK)
    elif i==15:
        plate();ball(d,14,15,9,6,copper);grill();ball(d,22,12,4,4,gold);blade(d,10,21,10,1)
    elif i==16:
        ball(d,15,21,11,5,cream);d.rectangle((4,14,26,21),bark[1],bark[0]);
        for x in (6,13,20):d.line((x,16,x+3,19,x+6,16),green[3],2);d.line((x,19,x+3,20),copper[2]);
        ball(d,15,12,12,5,cream);d.line((10,10,11,10),WHITE);d.line((18,11,19,11),WHITE)
    else:
        plate();
        if i in (20,21):
            ball(d,15,14,10,6,gold if i==20 else cream);garnish(i,20)
            if i==21:
                d.polygon((14,10,21,5,20,10,23,14),blue[2],blue[0]);ball(d,11,11,6,3,blue);d.point((8,10),INK);ball(d,21,15,4,3,copper)
        else:
            for x in [7,11,16,20,23]:blade(d,x,19,2*(x%3-1),10,green,4)
            for x,y,c in [(8,15,red),(14,17,orange),(22,14,gold),(21,19,red),(11,20,green)]:ball(d,x,y,4,3,c)
            if i==23:
                ball(d,15,13,9,6,copper);d.line((17,16,24,9),rice[3],3);ball(d,24,8,3,3,rice);ball(d,15,16,6,4,copper);spark(d,6,6,gold[4])
    return outline(im)

def fish_icon(i):
    im=canvas()
    d=ImageDraw.Draw(im)
    c=[blue,green,copper,plum,iron,orange,gold,red][(i+i//24)%8]
    h=3+(i//8)%3*2
    d.polygon([(3,10),(11,16),(3,22)],c[2],INK)
    d.polygon([(12,14),(14,6-i%3),(21,13)],c[1],INK)
    ball(d,17,16,10,h,c)
    for j in range(i//24):
        d.line((11+2*j,16-h+1,12+2*j,16),c[0])
    d.rectangle((22,14,24,16),INK)
    d.point((23,14),WHITE)
    if i%24 in [21,22,23]: spark(d,25,6,gold[4])
    return outline(im)

if __name__=='__main__':
    atlas=canvas(256,896)
    atlas.alpha_composite(Image.open(ROOT/'items.png'))
    farms=canvas(96*12,96)
    for k in range(4):
        for s in range(3):farms.alpha_composite(farm(k,s),((3*k+s)*96,0))
    icons=[rod(i) for i in range(3)]+[harvest(i) for i in range(4)]+[field_icon(farm(i,2),harvest(i)) for i in range(4)]+[harvest(i) for i in range(4,7)]+[meal(i) for i in range(24)]+[fish_icon(i) for i in range(120)]
    for i,im in enumerate(icons,64):atlas.alpha_composite(im,(32*(i%8),32*(i//8)))
    atlas.save(ROOT/'items4.png')
    farms.save(ROOT/'farms.png')
