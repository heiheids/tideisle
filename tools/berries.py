"""64px 果丛。列为常青/沙丘/红树/火山/雾杉；行是空枝、花期、结果。"""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter
from math import sin, cos

INK='#122139'
PALETTES=[
 '163f37 206338 459538 82c744 c5f467',
 '164247 25635b 329b77 7bc677 e2e889',
 '0d343e 115450 158467 30be78 9be574',
 '332043 592547 91374c d56248 ffad53',
 '192e55 224c68 287785 59b8a9 b9f8dc']
# 即使叶色接近果色，也用深边与高光标明可采摘部分。
FRUIT=['fd395b','f34485','ff912d','ffd834','b078ff']
BUNCHES=[[(15,32),(29,21),(45,30),(30,40)],[(14,26),(32,12),(48,22),(33,34)],[(13,29),(28,18),(48,24),(34,33)],[(13,31),(27,15),(47,27),(31,38)],[(16,33),(31,16),(47,31),(30,41)]]

def make(b,stage):
    tile=Image.new('RGBA',(64,64));d=ImageDraw.Draw(tile)
    c=['#'+x for x in PALETTES[b].split()]
    def oval(x,y,w,h,col,edge=None):d.ellipse((x-w,y-h,x+w,y+h),col,edge)
    def leaf(x,y,a,r,w):
        def pt(l,t):return round(x+l*sin(a)+t*cos(a)),round(y-l*cos(a)+t*sin(a))
        base,tip=pt(0,0),pt(r,0)
        left,right=pt(r*.48,-w),pt(r*.55,w)
        d.polygon([base,left,tip,right],c[2],c[0]);d.polygon([base,left,tip],c[3]);d.line((left,tip),c[4]);d.line((base,pt(r*.68,0)),c[1])
    for x in [16,25,39,47]:
        stem=[(x,58),(32+(x-32)//3,47),(32,29)]
        d.line(stem,INK,6);d.line(stem,'#804534',4);d.line(stem,'#d1894d',1)
    if b==1:
        # 沙丘：肉质茎带浅色针座。
        for x,y in [(31,43),(15,37),(46,34),(32,24),(28,45)]:
            oval(x,y,9,13,c[2],INK);oval(x-3,y-1,5,10,c[3]);oval(x-4,y-6,2,3,c[4]);
            for dx,dy in [(-4,4),(1,-3),(4,6)]:oval(x+dx,y+dy,1,1,c[1])
    else:
        for x,y in [(31,28),(18,37),(45,36),(32,47)]:
            if b==2:y-=5
            oval(x,y,13,10,c[0]);oval(x-1,y-3,12,8,c[1]);
            for i in range(7):
                a=(i-3)*.46
                leaf(x,y+3,a,[14,0,14,16,14][b]-(i%2)*3,[6,0,5,4,3][b])
            if b==4:
                for i in range(4):oval(x-6+i*4,y-7+i%2,3,1,'#dcffff')
    if b!=2:
        for i in range(7):leaf(15+i*6,55-i%2,(i-3)*.39,11+i%3*2,4)
    for x,y in BUNCHES[b]:
        if stage==1:
            for dx,dy in [(-2,0),(2,0),(0,-2),(0,2)]:oval(x+dx,y+dy,1,1,'#fff0d3')
            oval(x,y,1,1,'#ffad28')
        elif stage==2:
            for dx,dy in [(-3,0),(3,1),(0,5)]:
                oval(x+dx,y+dy,4,4,'#541c4a',INK);oval(x+dx,y+dy-1,3,2,'#'+FRUIT[b]);d.point((x+dx-1,y+dy-2),'#ffffff')
    out=Image.new('RGBA',tile.size,INK);out.putalpha(tile.getchannel('A').filter(ImageFilter.MaxFilter(3)));out.alpha_composite(tile)
    return out

if __name__=='__main__':
    atlas=Image.new('RGBA',(320,192))
    for b in range(5):
        for s in range(3):atlas.paste(make(b,s),(64*b,64*s))
    atlas.save(Path(__file__).resolve().parents[1]/'assets'/'berries.png')
