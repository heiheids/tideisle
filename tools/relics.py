"""幻想装备图标：斜向局部坐标绘制，最后统一描边。顺序对应 222–241。"""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter
from armor import PALETTES, INK

METALS = [PALETTES[1], PALETTES[2], '26434a 358176 7fd09c e7ffbd ffb653 32ffee', PALETTES[4], PALETTES[5]]


def icon(t, k):
    dark, mid, light, glare, gold, jewel = ['#'+c for c in METALS[t].split()]
    img = Image.new('RGBA', (96, 96))
    d = ImageDraw.Draw(img)

    def xy(u, v):
        return round(48+.707*(u+v)), round(48+.707*(v-u))

    def poly(points, c, edge=INK):
        d.polygon([xy(*p) for p in points], c, edge, width=2)

    def line(points, c, w=2):
        d.line([xy(*p) for p in points], c, width=w, joint='curve')

    def twin(points, c, axis=1, edge=INK):
        for s in (-1,1):
            poly([(x*s,y) if axis==0 else (x,y*s) for x,y in points],c,edge)

    def gem(x,y,r):
        for a,c in [(r+3,gold),(r,jewel)]:
            poly([(x-a-2,y),(x,y-a),(x+a+2,y),(x,y+a)],c)
        line([(x-2,y-1),(x+1,y-2)],'#ffffff')

    def rod(end):
        line([(-49,0),(end,0)],INK,12)
        line([(-49,0),(end,0)],dark,9)
        line([(-49,-2),(end,-2)],light,3)
        for x in range(-45,-22,6):
            line([(x-3,-4),(x,4)],INK,3)
            line([(x-1,-4),(x+2,4)],gold,1)
        gem(-48,0,4)

    if k==0:
        rod(-13)
        w=[8,10,12,11,13][t]
        twin([(-21,0),(-19,w),(30,w),(52,0)],light)
        poly([(-17,0),(-17,w-2),(29,w-2),(49,0)],mid,None)
        line([(-14,-w+3),(29,-w+3),(46,-2)],glare,3)
        line([(-15,0),(40,0)],dark,2)
        if t>=2:
            twin([(-16,3),(-2,w+5),(14,w+4),(4,w-2),(0,4)],gold)
            line([(-12,0),(20,0)],jewel,3)
        twin([(-24,0),(-24,14),(-16,24),(-11,23),(-16,13),(-12,0)],gold)
        if t>=3:
            twin([(-18,14),(-8,25),(7,25),(-2,20),(0,16)],light)
        gem(-17,0,7)
    elif k==1:
        rod(32)
        line([(-17,0),(20,0)],gold,3)
        if t in (0,1,3):
            poly([(12,0),(2,4),(-6,21),(-3,30),(1,21),(12,13)],jewel)
            line([(8,7),(-2,21)],glare)
        for i in range(max(0,t-1)):
            x=11+i*5
            twin([(x-5,2),(x,10+i*2),(x+13,14+i*3),(x+6,7),(x+7,3)],gold)
        twin([(12,0),(22,11),(54,0)],light)
        poly([(16,0),(23,9),(49,0)],mid,None)
        line([(20,-4),(25,-7),(46,-2)],glare,2)
        line([(20,0),(45,0)],dark)
        gem(14,0,5)
    elif k==2:
        rod(26)
        line([(-21,0),(9,0)],gold,4)
        poly([(4,-22),(27,-22),(34,-14),(34,14),(27,22),(4,22),(-2,13),(-2,-13)],mid)
        poly([(6,-20),(25,-20),(31,-13),(31,15),(22,10),(21,-10)],light,None)
        twin([(0,17),(3,29),(27,29),(31,17)],gold)
        twin([(5,19),(6,26),(23,26),(27,19)],mid,edge=None)
        twin([(5,19),(7,25),(10,25),(10,19)],glare,edge=None)
        if t>=1:
            twin([(0,8),(22,7),(34,13),(28,17),(6,14)],dark)
        if t>=2:
            twin([(1,21),(-10,26),(-4,14),(6,12)],light)
        if t>=3:
            poly([(29,-11),(45,0),(29,11),(23,0)],gold)
        gem(16,0,9)
    else:
        # 月弧沿局部纵轴对称；端部保留负空间，缩到快捷栏仍能区分。
        line([(-11,-43),(-24,0),(-11,43)],INK,4)
        line([(-11,-43),(-24,0),(-11,43)],glare,2)
        twin([(7,0),(4,13),(-4,23),(-15,32),(-12,45),(-6,35),(9,28),(20,11),(21,0)],mid)
        twin([(14,0),(12,14),(4,24),(-11,34),(7,26),(18,10),(18,0)],glare,edge=None)
        twin([(-17,33),(-12,46),(-6,36),(-1,32),(-8,26)],gold)
        if t>=1:
            twin([(8,10),(26,10),(17,20),(7,24)],light)
        if t>=2:
            twin([(-4,22),(11,23),(16,32),(4,29),(-6,30)],gold)
        if t>=3:
            twin([(18,5),(33,10),(25,17),(14,14)],gold)
        gem(14,0,7)
    if t==4:
        for x,y in [[(47,17),(78,47)],[(40,20),(76,54)],[(30,13),(82,60)],[(28,15),(83,50)]][k]:
            d.polygon([(x,y-8),(x+2,y-2),(x+6,y),(x+2,y+2),(x,y+8),(x-2,y+2),(x-6,y),(x-2,y-2)],glare)
    edge=Image.new('RGBA',img.size,INK)
    edge.putalpha(img.getchannel('A').filter(ImageFilter.MaxFilter(5)))
    edge.alpha_composite(img)
    assert all(2<=v<=94 for v in edge.getbbox()), (t,k,edge.getbbox())
    return edge


if __name__=='__main__':
    sheet=Image.new('RGBA',(384,480))
    for t in range(5):
        for k in range(4):
            sheet.paste(icon(t,k),(96*k,96*t))
    sheet.save(Path(__file__).resolve().parents[1]/'assets'/'relics.png')
