"""雾杉回廊的霜角夜枭。每行六帧：悬停、蓄力、出击、受创。无需运行时依赖。"""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter

ink, deep, blue, mid, ice, white = ('#090e26','#211e48','#354277','#5576a0','#81d8e6','#ecffff')
gold, amber, violet = '#ffe398','#be7649','#8157b6'

def frame(row, i):
    im=Image.new('RGBA',(64,64)); d=ImageDraw.Draw(im)
    rise=[0,-1,-2,-1,0,1][i]
    base=[0,-i//2,[1,3,4,2,1,0][i],[-3,-2,-1,0,1,0][i]][row]
    y=base+(rise if row==0 else 0)
    lift=[[0,3,5,2,-2,-3],[5,8,11,13,15,16],[14,6,-3,-6,-4,0],[-5,-6,-3,-2,0,1]][row][i]
    for s in [-1,1]:
        def pts(coords): return [(31+(s>0)+s*x,z+y) for x,z in coords]
        def poly(c,*coords): d.polygon(pts(coords),fill=c)
        def line(c,*coords): d.line(pts(coords),fill=c)
        # 尾羽与分层翼片，翼尖独立于头部起伏。
        for k in (2,1,0):
            x=k*5; z=57-k*3+rise
            poly(deep,(0,33),(x+6,41),(x+2,z),(x-3,z-6))
            line(mid,(x+4,43),(x+2,z-2),(x,z-5))
        for k in range(5):
            x=29-k*3; z=min(51-y,24+k*6-lift*(5-k)//5)
            poly(ink,(7,30),(x,z),(x-2,z+10),(9,44))
            poly(blue,(8,31),(x-1,z+2),(x-3,z+10),(8,41))
            poly(mid,(9,32),(x-1,z+2),(x-6,z+9))
            line(ice,(x-1,z+2),(x-4,z+7))
        poly(deep,(0,25),(12,25),(18,38),(12,37),(14,45),(6,42),(0,51))
        for k in (2,1,0):
            z=29+k*5
            poly(blue,(0,z),(13-2*k,z-3),(10-2*k,z+4),(0,z+9))
            line(mid,(0,z+7),(9-2*k,z+2))
        line(amber,(0,42),(9,36),(14,32)); line(gold,(0,41),(9,35))
        # 冰枝双角、耳羽和脸盘。
        poly(blue,(6,19),(15,13),(18,5),(18,13),(24,9),(20,16),(10,21))
        line(ice,(7,18),(16,13),(18,5)); line(white,(18,13),(24,9))
        line(ice,(13,15),(10,9),(10,7)); line(white,(14,14),(13,9))
        poly(deep,(0,14),(8,16),(16,15),(13,21),(15,28),(11,27),(13,32),(0,37))
        poly(mid,(0,16),(6,18),(14,16),(10,21),(12,27),(0,34))
        poly(ice,(0,24),(10,20),(9,26),(12,25),(7,31),(0,35))
        poly(white,(0,25),(10,22),(6,29),(0,34))
        poly(ink,(0,24),(11,20),(8,27),(4,29),(1,27))
        line(white,(0,22),(11,18),(15,15))
        if row==3 and i<3: line(gold,(2,26),(8,24))
        else:
            poly(gold if row!=1 else '#5affff',(2,25),(8,22),(7,26),(4,27))
            line(amber if row!=1 else blue,(5,24),(5,26))
            line(white,(6,24),(7,23))
        poly(amber,(0,27),(2,29),(0,33));line(gold,(0,27),(1,29))
        for z in [18,38]:
            poly(ink,(0,z-5),(4,z),(0,z+6));poly(violet,(0,z-4),(3,z),(0,z+4));line(ice,(0,z-3),(2,z),(0,z+3));line(white,(0,z-1),(0,z+1))
    mask=im.getchannel('A').filter(ImageFilter.MaxFilter(3))
    out=Image.new('RGBA',im.size,ink);out.putalpha(mask);out.alpha_composite(im)
    assert out.getbbox()[1]>0 and out.getbbox()[3]<64
    return out

if __name__=='__main__':
    sheet=Image.new('RGBA',(384,256))
    for row in range(4):
        for i in range(6): sheet.paste(frame(row,i),(64*i,64*row))
    sheet.save(Path(__file__).resolve().parents[1]/'assets/frostwing.png')
