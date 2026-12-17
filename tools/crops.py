"""Single plant sprites. 8 species x 3 growth stages, shared by world and inventory."""
from pathlib import Path
from PIL import Image, ImageDraw


def plant(kind, age):
    img = Image.new('RGBA', (24, 24))
    d = ImageDraw.Draw(img)
    # Shallow soil mound, with a flooded rim on rice only.
    d.ellipse((3, 14, 20, 21), '#532f30')
    d.ellipse((3, 13, 20, 19), '#b9693a')
    d.ellipse((4, 14, 19, 18), '#83442f' if kind != 1 else '#308ba5')
    for x, y in [(5, 15), (7, 18), (16, 17), (8, 14), (17, 15)]:
        d.line((x, y, x+1, y), '#e49c52' if kind != 1 else '#94e2c7')
    d.ellipse((8, 15, 15, 17), '#502c28')
    dark, green, light = [('#244031', '#459738', '#b8e548'),
                          ('#155143', '#2ea05a', '#a1e455'),
                          ('#174131', '#4b9838', '#96d84a'),
                          ('#1d513a', '#45a541', '#b4eb53'),
                          ('#274830', '#5f9c30', '#d1eb54'),
                          ('#194339', '#459738', '#b8e548'),
                          ('#164839', '#2ea05a', '#a1e455'),
                          ('#274830', '#5f9c30', '#d1eb54')][kind]

    def leaf(y, side, length):
        x = 12 if side == 1 else 11
        end = x + side * length
        d.polygon([(x, y+1), (x, y-2), (end-side*2, y-5), (end, y-5),
                   (end-side, y-2), (end-side*2, y-1)], dark)
        d.polygon([(x, y), (x, y-1), (end-side*2, y-4), (end-side, y-4),
                   (end-side*2, y-2)], green)
        d.line((x+side, y-2, end-side*2, y-4), light)

    top = [13, 9, (4, 7, 9, 9, 3, 4, 10, 9)[kind]][age]
    d.rectangle((11, top, 12, 16), dark)
    d.line((11, top, 11, 15), light)
    for side in [-1, 1]:
        leaf(14 + (side == -1), side, 4 + age*2)
        if age:
            leaf((8 if kind == 4 else 10) + (side == 1), side, age+4)
    if kind >= 5:
        if not age:
            if kind==5:
                d.line((11,11,11,8),light)
                d.line((12,10,14,8),green)
            else:
                d.line((11,16,6,16,4,14),dark)
                d.line((12,16,17,15,18,13),light)
        if age:
            if kind == 5:
                leaf(8, 1, 5)
            else:
                # 瓜蔓贴地向两侧伸展，幼果与成熟果共用同一落点。
                d.line((12,15,6,17,3,13,2,15),dark)
                d.line((12,15,17,17,21,14),green)
            if kind == 7: leaf(12,-1,7)
            for x,y in [(7,10),(15,8)]:
                d.line((x-1,y,x+1,y),'#ffb02f')
                d.line((x,y-1,x,y+1),'#fff5b0')
        if age == 2:
            if kind == 5:
                for x,y in [(5,9),(12,7),(10,13)]:
                    d.ellipse((x,y,x+5,y+5),'#8c2f22')
                    d.ellipse((x+1,y,x+4,y+3),'#ff492d')
                    d.line((x+1,y,x+3,y),dark)
                    d.point((x+1,y+1),'#ffdc98')
            elif kind == 6:
                d.ellipse((6,10,18,19),'#1a4234')
                d.ellipse((7,11,17,18),'#7bc832')
                for x in [9,12,15]:
                    d.line((x,11,x-1,14,x,18),'#238052')
                d.line((9,12,11,12),'#def477')
            else:
                d.ellipse((5,10,19,19),'#ce5517','#833720')
                for x in (6,12,9):
                    d.ellipse((x,11,x+6,18),'#ed6d1f','#b44814')
                    d.line((x+2,11,x+1,14,x+2,16),'#ffb22e')
                    d.point((x+2,12),'#fff09b')
                d.line((12,11,12,9,14,8),dark,2)
    elif age == 2:
        if kind in [0, 1]:  # wheat ear / bent rice panicle
            for i in range(6):
                x = 11 + ((i//2 if kind else 0) + i % 2 * 2 - 1)
                y = (8-i if not kind else 4 + abs(2-i))
                d.ellipse((x-1, y-1, x+1, y+1), '#a35119')
                d.line((x, y-1, x, y), '#fff080' if kind == 0 else '#fff9c0')
            if kind == 1:
                d.line((11, 8, 9, 4), '#ffb02f')
                d.line((9, 4, 6, 7), '#fff4a2', 2)
        elif kind == 2:
            for x, y in [(7, 7), (14, 6)]:
                d.ellipse((x-1, y-1, x+1, y+1), '#f2c1ff')
                d.point((x, y), '#f3982d')
            for x, y in [(8, 15), (13, 14)]:
                d.ellipse((x, y, x+4, y+3), '#9c501e', '#573721')
                d.line((x+1, y+1, x+3, y+1), '#ffd587')
        elif kind == 3:
            d.polygon([(8, 13), (10, 12), (14, 12), (15, 14), (10, 20)], '#873624')
            d.polygon([(9, 14), (11, 13), (14, 13), (11, 18)], '#ff761e')
            d.line((10, 14, 12, 14), '#ffca3c')
        else:
            d.ellipse((11, 5, 16, 13), '#ffa72c', '#82461b')
            for y in range(7, 12, 2):
                d.line((12, y, 15, y), '#ffe65c')
                d.point((13, y), '#fff5b0')
            leaf(14, 1, 7)
    return img


def produce_icon(kind, seed):
    # 背包果实沿用旧食材的深色窄轮廓与左上光源；地面仍保留 24 像素的短叶与土堆。
    from math import sqrt, sin
    img = Image.new('RGBA',(48,48))
    d = ImageDraw.Draw(img)
    edge = '#281a30'

    def lobe(x,y,w,h,colors,stripes=False):
        d.ellipse((x-w-2,y-h-2,x+w+2,y+h+2),edge)
        for j in range(-h,h+1):
            for i in range(-w,w+1):
                u,v=i/w,j/h
                if u*u+v*v>1: continue
                z=sqrt(1-u*u-v*v)
                k=max(0,min(6,int(2.2+3.9*(-0.42*u-0.64*v+0.64*z))))
                if stripes and sin(u*15+1.7*v*v+0.32*sin(j*1.8))>0.13:
                    k=max(0,k-3)
                d.point((x+i,y+j),colors[k])
    if kind == 0:
        lobe(24,26,17,15,['#771a31','#a71e21','#d12b1d','#eb321f','#f64320','#ff5a28','#ff8844'])
        d.line((11,24,13,20,16,18),'#ffeab8',2)
        d.point((11,27),'#fff2c4')
        d.polygon([(12,9),(21,10),(23,4),(27,4),(26,10),(38,11),(30,15),(32,20),(23,16),(16,19),(19,14)],'#243021')
        d.polygon([(15,10),(23,12),(24,6),(26,6),(25,12),(34,12),(27,14),(30,17),(24,14),(18,17),(21,13)],'#6cab22')
        d.line((19,11,24,13,30,12),'#caef43')
    elif kind == 1:
        lobe(24,25,19,16,['#123732','#21552e','#318331','#6dad2d','#8ecc31','#b0e054','#dbec6b'],True)
        d.line((10,21,13,17,17,15),'#efff9e',2)
        d.line((39,23,43,19,42,13,39,12,38,15),edge,2)
        d.line((40,22,43,18,41,13),'#9eca33')
    else:
        colors=['#7a2b1b','#ae351a','#dd5011','#f8760f','#ff9621','#ffbf38','#ffe476']
        for x,w,h in [(13,8,12),(35,8,12),(18,9,14),(30,9,14),(24,7,15)]:
            lobe(x,26,w,h,colors)
        d.line((23,14,24,9,31,5),edge,6)
        d.line((22,14,24,8,30,5),'#7eaa26',3)
        d.line((22,12,24,8,29,5),'#d9ed53')
    if seed:
        emblem=img.resize((24,24),Image.Resampling.NEAREST)
        d.rectangle((0,0,47,47),(0,0,0,0))
        d.rectangle((6,5,38,42),'#8d4930',edge,2)
        d.rectangle((8,8,35,38),'#d6944b')
        d.rectangle((9,12,35,35),'#f9d88c')
        d.line((9,8,35,8),'#fff2ad',2)
        d.line((10,14,35,14),'#fff0b5')
        for x in range(10,35,4):d.point((x,38),'#7d3820')
        img.alpha_composite(emblem,(10,11))
        for x,y in [(28,36),(36,30),(35,38)]:
            d.ellipse((x,y,x+8,y+5),['#fdbd45','#5f3e37','#f6d886'][kind],edge)
            d.line((x+2,y+2,x+4,y+1),['#fff8ad','#d89f68','#fff8e0'][kind])
    return img.resize((96,96),Image.Resampling.NEAREST)


if __name__ == '__main__':
    sheet = Image.new('RGBA', (24 * 24, 24))
    for i in range(24):
        sheet.paste(plant(*divmod(i, 3)), (24*i, 0))
    sheet.resize((96*24, 96), Image.Resampling.NEAREST).save(
        Path(__file__).resolve().parents[1] / 'assets' / 'crops.png')
