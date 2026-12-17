"""异兽图集。每行一种形态，每帧 48 px，后三行为首领。"""
from PIL import Image, ImageDraw, ImageFilter
from pathlib import Path
import math
atlas=Image.new("RGBA",(288,288))
ink="#19203a"
for row in range(6):
 for f in range(6):
    im=Image.new("RGBA",(48,48));d=ImageDraw.Draw(im)
    boss=row>=3;k=row%3
    a=f*math.pi/3
    lift=round(1.7*math.sin(a))
    def poly(p,c,b=ink):d.polygon(p,c,b)
    def line(p,c,w=1):d.line(p,c,w)
    def dot(x,y,r,c):d.ellipse((x-r,y-r,x+r,y+r),c)
    def rock(x,y,w,h):
        def shape(t):return [(x+round(u*w*t),y+round(v*h*t)) for u,v in [(-1,-.4),(-.42,-1),(.6,-.94),(1,-.25),(.85,.77),(.1,1),(-.76,.76)]]
        pts=shape(1)
        poly(pts,"#485576")
        poly([*pts[:4],(x+w//3,y+h//2),(x-w//2,y+h//3)],"#768ba0","#77879b")
        line(pts[:3],"#c0d2ce",2)
        line([x-w//2,y-h//2,x-1,y-1,x-3,y+2],"#384761")
    def horn(x,y,c):
        poly([(x-3,y),(x-2,y-6),(x+1,y-10),(x+3,y-4),(x+2,y+2)],c)
        line([x-1,y-2,x+1,y-8],"#fff9c3")
    def eyes(y,c):
        for s in [-1,1]:
            x=24+s*6
            line([x-s*3,y+1,x+s*3,y-1],ink,5)
            line([x-s*2,y+1,x+s*2,y-1],c,2)
            d.point((x,y),"white")
    if k==0:
        for s in [-1,1]:
            rock(24+s*8,37+s*lift,6,5)
            rock(24+s*14,22+lift,7,7)
            rock(24+s*17,32-s*lift,5,6)
            if boss:horn(24+s*14,19+lift,"#56b9ef")
        rock(24,27+lift,10,9)
        rock(24,18+lift,10,9)
        for s in [-1,1]:
            line([24+8*s,26+lift,24,32+lift],"#293852",2)
            line([24+7*s,26+lift,24,31+lift],"#ffba51" if boss else "#9dfbe4")
            if boss:horn(24+s*6,13+lift,"#64dbc7")
        eyes(19+lift,"#fff163" if boss else "#88feff")
        dot(24,31+lift,3,ink);dot(24,31+lift,2,"#ffcf6a" if boss else "#65ffdc")
    elif k==1:
        y=20+lift
        for x in [8,16,27,36]:
            dot(x,38,4,"#7f4044")
        d.ellipse((5,y-4,42,40),"#743e4a",ink)
        d.ellipse((7,y-5,39,36),"#ad5f45")
        d.ellipse((12,y-6,35,30),"#ca8050")
        for x in [13,24,33]:
            line([x,y+5,x,y+11+(x%4)],"#ca8050",4)
        line([12,y,17,y-4,24,y-5],"#ffbd6c",2)
        for x in [11,17,28,35]:
            dot(x,y+13+x%3,1,"#f6a252")
        for x in [16,26]:
            poly([x,y-6,x-5,y-10,x-6,y-14,x-1,y-12,x+1,y-6],"#79b65e")
        if boss:
            poly([12,y-6,10,y-15,17,y-11,23,y-18,29,y-11,37,y-15,35,y-6],"#ffc454")
            dot(23,y-10,2,"#8b38ae")
        eyes(y+5,"#fff27c")
        line([20,y+11,23,y+13,27,y+11],ink,2)
    else:
        y=28+lift
        for x in range(10,39,6):
            phase=math.sin(a+x)
            top=round(y-17+phase*4-6*(x==22))
            poly([(x-6,y),(x-5,top+5),(x+round(4*phase),top),(x+3,top+9),(x+6,y)],"#ff552f","#a1343a")
            poly([x-4,y,x,top+6,x+4,y],"#ffa834","#ff9125")
        d.ellipse((8,y-11,40,y+12),"#ff8c24","#ff5928")
        d.ellipse((11,y-9,37,y+9),"#ffd453")
        poly([12,y-5,18,y-7,25,y-3,31,y-8,37,y-4,34,y+4,25,y+9,15,y+4],"#672944")
        eyes(y,"#fffabb")
        for s in [-1,1]:
            dot(24+s*18,y+4*s,3,"#ff6a29");dot(24+s*18,y+4*s,1,"#fff18d")
            if boss:
                poly([24+s*10,y-3,24+s*17,y-14,24+s*12,y-19,24+s*12,y-12,24+s*6,y-5],"#722645")
        if boss:horn(24,y-7,"#ed3841")
    edge=Image.new("RGBA",im.size,ink)
    edge.putalpha(im.getchannel("A").filter(ImageFilter.MaxFilter(3)))
    edge.alpha_composite(im);atlas.alpha_composite(edge,(48*f,48*row))
atlas.save(Path(__file__).resolve().parents[1]/'assets'/'elementals.png')
