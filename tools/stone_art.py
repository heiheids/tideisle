"""普通矿脉和七种原石共用 minerals.chunk 的断面光向与 outcrops 的三种构图。
列号顺序对应 339..345。另画背包小块，避免把地面碎屑缩成看不清的点。
"""
from PIL import Image, ImageDraw, ImageFilter
import minerals as m
from outcrops import ROCKS

RAMPS = [s.split() for s in (
    '#40324f #785272 #ab7392 #dfa9bd #ffe1df #fff8ef',
    '#141926 #233144 #36435a #4c6070 #71848e #adc4c9',
    '#160e2b #221539 #3a245c #583679 #8766ac #ebc7ff',
    '#542035 #862e3b #bf4d48 #e77f6e #ffb690 #fff2ce',
    '#43455e #767997 #a3a7bb #caceda #eeeae1 #fffff9',
    '#6d352c #a25832 #cd873f #edac52 #ffdb88 #fff8cf',
    '#232636 #36414c #505c64 #70817b #9dad9c #dee8cd')]

def face(i,x,y,w,h,seed):
    c=RAMPS[i]
    if i==6:
        # 页岩断板层层错开，亮面只留窄边。
        for j in [1,0,-1]:
            a=x+(j%2)*2-1
            b=y+j*h//2
            m.chunk(a,b,w-abs(j)*2,h//2,c,seed+j)
            m.pen.line([(a-w//2,b),(a,b-2),(a+w//2,b-2)],c[5],1)
        return
    m.chunk(x,y,w,h,c,seed)
    if 3<=i<=5:
        # 方解石脉绕过顶面，延伸到斜面上。
        def line(path,t):
            m.pen.line([(x+round(u*w/10),y+round(v*h/10)) for u,v in path],c[t])
        line([(-7,-2),(-4,-3),(-1,-1),(1,-1),(2,2),(5,4)],5)
        line([(-2,-1),(-1,-4),(2,-5),(3,-7)],2)
        line([(3,1),(6,1),(7,0)],4)
    elif i==1:
        for a,b in [(-4,-2),(-1,0),(2,-3),(4,2)]:
            u,v=x+a*w//8,y+b*h//8
            m.pen.line((u,v,u+1,v),c[1])
            m.pen.point((u,v+1),c[4])
    elif i==2:
        for dx in (-4,0):
            m.pen.line((x+dx-1,y-1,x+dx+3,y-5),c[5 if dx else 4])
    else:
        for dx,dy in [(-4,1),(3,-1),(0,3),(5,-3)]:
            m.pen.line((x+dx,y+dy,x+dx+1,y+dy-2),c[5])

def outlined(im):
    out=Image.new('RGBA',im.size,m.INK)
    out.putalpha(im.getchannel('A').filter(ImageFilter.MaxFilter(3)))
    out.alpha_composite(im)
    return out

def deposit(i,v):
    im=Image.new('RGBA',(64,80))
    m.pen=ImageDraw.Draw(im)
    seed=470+i*93+v*21
    c=RAMPS[i]
    for j,(x,y,w,h) in enumerate(ROCKS[v]):
        face(i,x,y,w-(2 if i==6 else 0),h,seed+j)
    if i in [0,2]:
        x,y,_,_=ROCKS[v][0]
        for dx,lean in [(-4,-6),(4,3)]:
            m.prism(x+dx,y+5,5,22 if dx<0 else 28,lean,c)
    for j,(x,r) in enumerate([(9,4),(17,8),(30,6),(41,9),(51,6),(56,3)]):
        m.chunk(x,71-r//2,r,r-1,m.COAL if j in [0,3] else c,seed+8+j)
    for j,x in enumerate([12,24,46,54]):
        m.chunk(x,74-(v+j)%3,3,2,c if j%2 else m.COAL,seed+16+j)
    return outlined(im)

def icon(i):
    im=Image.new('RGBA',(96,96))
    m.pen=ImageDraw.Draw(im)
    for j,box in enumerate([(52,39,30,28),(29,58,21,21),(63,63,23,17),(21,76,10,7)]):
        face(i,*box,543+i*17+j)
    if i in [0,2]:
        m.prism(37,52,10,35,-11,RAMPS[i])
        m.prism(53,53,11,42,5,RAMPS[i])
    return outlined(im)

if __name__=='__main__':
    atlas=Image.new('RGBA',(7*64,3*80))
    for i in range(7):
        for v in range(3):
            atlas.paste(deposit(i,v),(64*i,80*v))
    atlas.save(m.ROOT/'assets'/'stone_beds.png')
