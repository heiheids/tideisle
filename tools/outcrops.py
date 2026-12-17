"""地表矿床：8 列按资源号，3 行分别是偏峰、双峰、低矮横脉。足点 (32,77)。"""
from PIL import Image, ImageDraw, ImageFilter
import minerals as m

# 每座矿床独立绘制母岩、矿物露头、前景碎砾，不缩放背包图标。
ROCKS = [
    [(39,49,16,24),(22,58,16,16),(48,64,11,10)],
    [(21,51,14,22),(42,54,15,20),(31,63,14,10)],
    [(18,61,13,12),(32,54,16,19),(47,60,12,13)],
]
VEINS = [[(13,60),(24,53),(36,49),(42,36),(48,58)],
         [(17,45),(21,57),(32,61),(42,52),(49,44)],
         [(12,62),(21,57),(32,46),(42,53),(51,60)]]
SPIRES = [[(22,34,-12),(37,55,6),(43,32,11),(28,26,-3)],
          [(21,49,-5),(40,46,8),(35,30,-6),(46,22,5)],
          [(22,34,-10),(32,42,0),(40,36,11),(30,23,-6)]]


def deposit(i,v):
    tile=Image.new('RGBA',(64,80));m.pen=ImageDraw.Draw(tile)
    c=m.ORES[i]; rock=m.RUST if i==2 else m.COAL
    seed=31*i+v*101
    for j,(x,y,w,h) in enumerate(ROCKS[v]):
        m.chunk(x,y,w,h,rock,seed+j)
    path=VEINS[v]
    if i in (3,6,7):
        for j,(x,h,lean) in enumerate(SPIRES[v]):
            height=round(h*{3:.64,6:.83,7:1}[i])
            m.prism(x,67,6 if i==3 else 8,height,lean,c)
    elif i:
        m.pen.line(path,c[1],6);m.pen.line(path,c[4],2)
        for j,(x,y) in enumerate(path):
            r=[6,8,9,7,6][j]
            m.chunk(x,y,r,r+int(i==4)*3,c,seed+10+j)
        if i==1:
            for j,(x,y) in enumerate(path[1:4]):m.chunk(x-5,y+7,4,4,m.METALS[6],j)
    else:
        for j,(x,y) in enumerate(path[1:4]):m.chunk(x,y,10,11,c,seed+18+j)
    for j,x in enumerate([9,18,28,40,50,56]):
        r=[4,9,6,8,6,3][j]
        m.chunk(x,71-r//2,r,r-1,rock if j%2 else c,seed+30+j)
    for j,x in enumerate([12,24,46,54]):
        m.chunk(x,74-(v+j)%3,3,2,c if j%2 else rock,seed+42+j)
    if i>=4:
        x,y=path[2] if i in (4,5) else (SPIRES[v][1][0],42)
        m.star(x-2,y-4,4)
    out=Image.new('RGBA',tile.size,m.INK)
    out.putalpha(tile.getchannel('A').filter(ImageFilter.MaxFilter(3)))
    out.alpha_composite(tile)
    return out


if __name__=='__main__':
    atlas=Image.new('RGBA',(512,240))
    for v in range(3):
        for i in range(8):atlas.paste(deposit(i,v),(i*64,v*80))
    atlas.save(m.ROOT/'assets'/'outcrops.png')
