"""采集图标：列为工具种类，行为材质；钓竿另排，避免 33 与 64–66 混排。"""
from PIL import Image, ImageDraw, ImageFilter
from minerals import METALS, INK, ROOT

STONE = '#2c2534 #493d49 #716272 #9c8990 #ccb8ab #f6e5c2'.split()
WOOD = '#502030 #72322b #a7512d #d17b3b #f7b765 #ffe297'.split()
CORD = '#593229 #8e542e #c18949 #e8ae62 #ffdc93 #fff5cd'.split()
IRON, ALLOY = METALS[1], METALS[6]
GOLD = METALS[4]


def poly(points, color):
    d.polygon(points, color)


def bead(x, y, r, c):
    for size, color in [(r, INK), (r-2, c[2]), (r-3, c[4])]:
        d.ellipse((x-size, y-size, x+size, y+size), color)
    d.line((x-2, y-2, x+1, y-2), c[5], 2)


def band(x, y, c, size=6):
    for dy, width, col in [(0, 6, c[0]), (-1, 4, c[3]), (-2, 2, c[5])]:
        d.line((x-size, y-size+dy, x+size, y+size+dy), col, width)


def handle(t, end=(68, 28)):
    c = [WOOD, WOOD, ALLOY][t]
    for off, w, k in [(0, 13, 0), (0, 10, 2), (-2, 6, 3), (-3, 2, 4)]:
        d.line((14+off, 82, end[0]+off, end[1]), c[k], w)
    for x in range(16, 35, 5):
        band(x, 96-x, [CORD, METALS[0], METALS[5]][t], 5)
    if t:
        for x in [14, 36, 48]:
            band(x, 96-x, IRON if t == 1 else GOLD)
    if t == 2:
        bead(15, 81, 7, ALLOY)
        d.line((36, 55, 43, 48), ALLOY[5], 2)


def axe(t, c):
    handle(t, (75, 21))
    top = [[(36, 27), (42, 16), (52, 10), (64, 9), (70, 16), (66, 29), (60, 42), (51, 45)],
           [(25, 30), (33, 24), (44, 13), (51, 6), (69, 18), (73, 26), (56, 43), (46, 39)],
           [(19, 31), (34, 23), (45, 11), (46, 5), (59, 11), (65, 20), (73, 25), (58, 44), (47, 35), (41, 38)]][t]
    poly(top, c[1]); poly(top[:4]+[(61, 23), (49, 35)], c[3])
    if not t:
        poly([(36, 27), (42, 16), (52, 10), (49, 26), (58, 33), (51, 45)], c[4])
        poly([(42, 17), (53, 13), (49, 24)], c[5]); poly([(52, 28), (56, 14), (63, 19)], c[2])
        for x in (58, 63, 68): band(x, 96-x, CORD, 9)
        d.line((54, 41, 70, 22), CORD[5], 3)
    else:
        poly([top[0], top[1], top[2], top[3], (56, 16), (47, 28), (36, 34)], c[5])
        poly([(48, 29), (56, 16), (61, 22), (58, 30)], c[4])
        poly([(57, 36), (69, 21), (86, 34), (73, 49)], c[0]); poly([(63, 33), (70, 25), (82, 35), (74, 43)], c[3])
        band(64, 32, GOLD if t == 2 else IRON, 8); bead(65, 31, 6, GOLD)
        if t == 2:
            d.line((35, 30, 45, 27, 54, 17), GOLD[3], 3); bead(48, 28, 5, ALLOY)


def pick(t, c):
    handle(t, (73, 23))
    edge = [[(18, 14), (38, 10), (53, 15), (68, 25), (78, 40), (83, 58), (80, 72)],
            [(12, 13), (35, 8), (54, 12), (72, 24), (84, 43), (87, 60), (82, 80)],
            [(9, 16), (29, 7), (46, 9), (69, 22), (84, 40), (88, 63), (80, 85)]][t]
    inner = [(73, 54), (64, 42), (50, 30), (35, 22)]
    poly(edge+inner, c[0]); poly(edge+[(78, 51), (68, 36), (47, 23)], c[2]); poly(edge[:4]+[(57, 26), (40, 18)], c[4]); d.line(edge[:3], c[5], 2)
    poly([edge[4], edge[5], edge[6], (80, 55)], c[4]); poly([(36, 12), (56, 15), (46, 20)], c[5])
    if t == 0:
        for x in [53, 58, 63]:band(x, 88-x, CORD, 8)
        d.line((49, 39, 68, 19), CORD[4], 3)
    else:
        for x in [55, 68]:band(x, 96-x, GOLD if t == 2 else IRON, 8)
        bead(62, 34, 8, GOLD if t == 1 else ALLOY)
        if t == 2:
            for path in [[(23, 14), (36, 12), (49, 19)], [(77, 42), (83, 55), (82, 73)]]:
                d.line(path, GOLD[4], 3)


def shovel(t, c):
    handle(t, (57, 39))
    rim = [[(41, 26), (55, 12), (73, 9), (83, 13), (86, 25), (84, 38), (69, 53)],
           [(36, 27), (51, 12), (68, 8), (87, 9), (88, 27), (84, 43), (69, 58)],
           [(33, 27), (52, 9), (71, 12), (89, 7), (84, 26), (87, 44), (69, 61)]][t]
    poly(rim, c[0]);poly(rim[:6]+[(63, 46)], c[2]);poly(rim[:4]+[(54, 36)], c[4]);poly([rim[3],rim[4],rim[5],(69,48),(78,29)],c[3])
    d.line(rim[1:4], c[5], 3);poly([(45, 40), (77, 19), (56, 50)], c[1]);poly([(45, 40), (77, 19), (52, 45)], c[5])
    for x in (45, 51):band(x, 96-x, [CORD, IRON, GOLD][t], 7)
    if t:
        p=[(10, 73), (23, 64), (32, 73), (23, 86), (10, 73)]
        for w,k in [(9,0),(6,3),(2,5)]:d.line(p,c[k],w)
    if t == 2:
        bead(55, 41, 7, ALLOY);d.line((44, 26, 55, 16, 66, 17), GOLD[4], 3)


def rod(t):
    c=[WOOD, METALS[0], IRON, ALLOY][t]
    # 浮标和线轮在竿身右侧保留独立轮廓，小尺寸下与采集工具区分。
    path=[(13,82),(36,53),(57,29),(70,18),(83,13)]
    d.line([(82,14),(79,40),(75,58)],'#b6ede5',2)
    for w,k in [(8,0),(6,3),(2,5)]:d.line(path,c[k],w)
    for i in range(5):band(14+i*4,81-i*5,WOOD if t<2 else METALS[5],4)
    trim=GOLD if t in (1,3) else CORD
    for x,y in path[1:]:band(x,y,trim,4)
    if t:
        d.line((32,58,45,65),c[1],6);bead(45,64,10+t,c);bead(45,64,6,trim)
        d.line((46,63,54,72),trim[4],3);bead(55,73,4,c)
    hue=['#ff5744','#ff9739','#5eb5ff','#37ffd0'][t]
    d.line((75,45,75,75),trim[4],3);d.ellipse((67,50,83,70),'#fffadb');d.pieslice((67,50,83,70),180,360,hue);d.line((68,60,82,60),INK,2)
    if t==3:bead(75,60,5,ALLOY)


def tile(fn,*args):
    global d
    im=Image.new('RGBA',(96,96));d=ImageDraw.Draw(im);fn(*args)
    base=Image.new('RGBA',im.size,INK);base.putalpha(im.getchannel('A').filter(ImageFilter.MaxFilter(5)));base.alpha_composite(im)
    return base


if __name__=='__main__':
    tools=Image.new('RGBA',(288,288)); rods=Image.new('RGBA',(384,96))
    for t,c in enumerate([STONE,IRON,ALLOY]):
        for col,fn in enumerate([axe,pick,shovel]):tools.paste(tile(fn,t,c),(col*96,t*96))
    for t in range(4):rods.paste(tile(rod,t),(t*96,0))
    for name,im in [('gathering',tools),('rods',rods)]:im.save(ROOT/'assets'/f'{name}.png')
