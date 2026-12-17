"""运行 python tools/kitchen.py 生成厨房附加图集。每行 16 格：292–318、416–418。"""
from pathlib import Path
from PIL import Image, ImageDraw

assets = Path(__file__).resolve().parents[1] / 'assets'
icons = Image.open(assets / 'inventory.png').convert('RGBA')
sheet = Image.new('RGBA', (1536, 192))
ink = '#251c31'


def save(n, tile):
    assert tile.getbbox() and all(2 <= v <= 94 for v in tile.getbbox()), (n, tile.getbbox())
    sheet.paste(tile, (n % 16 * 96, n // 16 * 96))


def oven(frame):
    # 砖砌圆顶、青铜外框、玄武岩底座。火苗跟炉膛在同一张图，不从远景漏出炉墙。
    im = Image.new('RGBA', (48, 48))
    d = ImageDraw.Draw(im)
    box, poly, circle = d.rectangle, d.polygon, d.ellipse
    for bounds, fill in [((31,4,39,22),'#b6502c'), ((29,2,41,7),'#48536a'), ((29,5,41,8),'#bf7740')]:
        box(bounds,fill,ink)
    box((31,3,39,3),'#b4cede');box((32,6,37,6),'#ffe588')
    circle((4,9,43,44),'#773737',ink)
    for y,l,r in [(10,18,29),(13,13,34),(17,9,38),(21,7,40),(25,6,41),(29,5,42),(33,5,42)]:
        x = l
        while x <= r:
            b = min(r,x+(4 if x == l and y%8 == 5 else 8))
            box((x,y,b,y+2),'#d9793b' if x < 25 else '#a54930')
            box((x,y,b,y),'#ffb857' if x < 25 else '#d87538')
            x=b+2
    for x in (5,35):
        box((x,29,x+7,44),'#563636',ink);box((x+1,30,x+5,33),'#9d5934')
    box((3,34,44,41),'#424259',ink);box((4,35,43,36),'#8e91a1')
    for x in range(6,44,8):
        box((x,37,x+2,39),'#2d2232');box((x,37,x+1,38),'#ffbe4e')
    for r,c in [(15,ink),(14,'#8d532f'),(13,'#ffcf67'),(12,'#dd8440'),(10,ink),(8,'#421f2a')]:
        d.pieslice((24-r,30-r,24+r,30+r),180,360,c)
        box((24-r,30,24+r,34),c)
    poly([(21,14),(24,11),(27,14),(26,20),(22,20)],'#ffde75',ink)
    box((23,14,25,17),'#34b9c1');box((23,14,24,15),'#d3fff4')
    if frame:
        for i,c in enumerate(['#ec451f','#ff9a1e','#fff373','#fffed3']):
            x=24+(-1)**frame
            poly([(17+i,33),(17+i,26+i),(21,28+i),(x,21+i*3),(26,27+i),(31-i,24+i*2),(31-i,33)],c)
    else:
        for x in (18,23,27):
            box((x,31,x+3,33),'#7e5038');box((x,31,x+2,31),'#b77944')
    box((9,34,39,39),'#53637a',ink);box((10,35,38,36),'#b7c6c7');box((11,35,29,35),'#fcf7ce')
    return im.resize((96,96),Image.Resampling.NEAREST)


def pit():
    im=Image.new('RGBA',(48,48));d=ImageDraw.Draw(im)
    d.ellipse((5,27,42,43),'#493337',ink)
    for x,y in [(11,30),(18,28),(27,28),(35,30),(39,34),(35,38),(28,40),(20,40),(12,38),(8,34)]:
        d.ellipse((x-4,y-3,x+4,y+3),'#747388',ink)
        d.ellipse((x-3,y-2,x+1,y),'#c5c6cb')
    for x,a in [(11,1),(34,-1),(17,1)]:
        d.line((x,24,x+a*17,36),ink,7);d.line((x,24,x+a*17,36),'#935034',5)
        d.line((x,23,x+a*17,35),'#e69a55',2)
        d.ellipse((x-3,21,x+3,27),'#f3b669',ink);d.point((x,24),ink)
    return im.resize((96,96),Image.Resampling.NEAREST)


# 同一底图可切不同颜色的熟度。每道菜独立排布主材、配料和盛器，不能只给生食加角标。
def piece(item,w,h,hue=0):
    x,y=item%16*96,item//16*96
    im=icons.crop((x,y,x+96,y+96));im=im.crop(im.getbbox())
    if hue:
        a=im.getchannel('A');rgb=im.convert('RGB').convert('HSV');channels=list(rgb.split())
        channels[0]=channels[0].point(lambda v:(v+hue)%256)
        im=Image.merge('HSV',channels).convert('RGB');im.putalpha(a)
    return im.resize((w,h),Image.Resampling.LANCZOS)


def plate(n,kind,ingredients):
    im=Image.new('RGBA',(96,96));d=ImageDraw.Draw(im)
    if kind:
        accent,edge,dark=[('#f8dd94','#13888e','#13395a'),('#ffdb87','#bf5e31','#5e2930'),('#e7fcff','#539ccd','#263961'),('#ffe98e','#9c4471','#3c2040')][kind-1]
        for r,b,c in [(0,90,ink),(3,87,dark),(5,83,edge),(5,79,accent),(8,76,ink),(10,75,edge),(13,70,dark)]:
            d.ellipse((3+r,28+r//2,92-r,b),c)
        for x,y in [(18,74),(29,78),(47,80),(65,78),(76,74)]:
            d.polygon([(x-3,y),(x,y-2),(x+3,y),(x,y+2)],accent)
    for item,x,y,w,h,*hue in ingredients:
        im.alpha_composite(piece(item,w,h,*hue),(x,y))
    save(n-292,im)


save(0,oven(0));save(27,pit());save(28,oven(1));save(29,oven(2))
plate(293,1,[(78,10,18,76,48)])
plate(294,2,[(91,28,8,41,39),(91,10,29,39,37),(91,46,26,38,39),(268,33,41,28,27)])
plate(295,3,[(269,12,11,49,37),(269,43,26,42,34),(269,18,35,44,34),(82,28,40,26,20)])
plate(296,4,[(76,11,14,74,52,11),(75,9,28,34,35)])
plate(297,1,[(97,12,15,72,51,16),(70,27,10,43,32)])
plate(298,4,[(81,12,20,71,48,-36),(75,29,6,36,32)])
plate(299,0,[(88,6,22,84,61,27),(268,13,13,36,33),(269,45,21,33,26)])
plate(300,2,[(98,12,14,73,51),(3,15,5,47,34),(269,47,28,37,31)])
plate(301,1,[(80,12,13,70,53,-12),(76,17,32,48,28,12)])
plate(302,3,[(82,13,28,43,36,5),(82,39,13,44,39,5),(70,35,37,44,32)])
plate(303,0,[(86,14,11,68,77,0),(75,9,47,42,39),(69,48,36,40,45)])
plate(304,0,[(88,5,20,86,66),(269,22,9,43,32),(70,43,19,32,25)])
plate(305,1,[(91,14,14,68,52),(93,25,9,49,29),(268,12,27,30,29),(69,55,32,27,33)])
plate(306,2,[(76,20,14,36,29,15),(76,46,23,39,29,12),(76,28,34,41,31,13),(70,9,25,31,30)])
plate(307,0,[(89,5,21,86,63),(4,12,10,30,35),(75,44,14,32,31)])
plate(308,3,[(97,10,16,76,51,19),(93,23,7,53,35)])
plate(309,2,[(97,11,14,74,52,-6),(69,11,26,32,37),(68,42,33,35,27)])
plate(310,4,[(97,11,14,74,54,-26),(75,28,10,36,34)])
plate(311,1,[(82,10,15,74,50),(268,11,30,31,28),(269,45,6,36,32)])
plate(312,0,[(79,4,7,63,82),(79,28,15,64,75,-19),(75,51,48,38,37)])
plate(313,0,[(96,5,19,86,66,7),(269,12,15,27,25),(78,29,14,53,37)])
plate(314,3,[(91,13,11,42,45,8),(91,42,19,44,46,7),(69,17,34,35,30)])
plate(315,2,[(101,9,7,78,56),(68,9,30,29,23),(70,46,32,39,33)])
plate(316,1,[(80,9,12,73,55,8),(3,25,15,43,29),(269,52,38,30,24)])
plate(317,4,[(80,11,13,72,52,-15),(75,20,5,42,38),(4,49,20,32,33)])
plate(318,2,[(101,15,5,67,49),(269,10,24,35,30),(78,29,24,56,40),(268,13,42,27,25)])
sheet.save(assets/'kitchen.png',optimize=True)
