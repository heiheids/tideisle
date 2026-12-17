"""四种小动物的移动周期，各行朝右，足底 y=56。"""
from pathlib import Path
from PIL import Image, ImageDraw
ROOT=Path(__file__).resolve().parents[1]
ink='#28203a';snow='#faffff';ice='#b7d9ee';blue='#6384ac';rose='#ff95ae';cream='#ffe5be';gold='#ffb43e';fur='#a75842';dark='#613747'

def frame(row,f):
    im=Image.new('RGBA',(64,64));d=ImageDraw.Draw(im)
    def oval(x,y,w,h,c,b=ink):d.ellipse((x-w,y-h,x+w,y+h),c,b)
    def line(ps,c,w=2):d.line(ps,c,w)
    def poly(ps,c):d.polygon(ps,c,ink)
    def eye(x,y):
        oval(x,y,2,3,ink);d.point((x,y-1),snow)
    gait=[0,3,4,0,-3,-4][f]
    if row==0:
        # 蹬地、腾空、收腿，耳尖在落地时滞后。
        y=42-[0,3,9,11,7,1][f];x=39+[0,1,2,3,2,1][f]
        oval(14,y,6,6,ice);oval(27,y,14,11,ice);oval(27,y-3,12,8,snow,None)
        for a in [24,38]:
            u=a+([-2,-4,-7,-4,1,3][f] if a==24 else [1,2,4,6,3,2][f]);v=y+12
            line([(a,y+4),(u,v),(u+4,v)],ink,6);line([(a,y+4),(u,v),(u+4,v)],snow,4)
        oval(23,y+3,8,8,snow,blue)
        for j in [0,1]:
            a=x-6+j*8;b=a-6-j*3-[0,2,4,6,4,1][f];v=y-27+j*3
            poly([(a-3,y-10),(b-3,v+3),(b,v),(b+4,v+2),(a+4,y-9)],ice if j else snow)
            line([(b,v+4),(a,y-13)],rose,3)
        oval(x,y-5,11,10,snow);eye(x+4,y-6);line([(x-3,y-2),(x+1,y-2)],rose);oval(x+10,y-3,1,1,rose)
    elif row==1:
        y=34+[0,-1,0,1,0,-1][f];x=44
        for i in range(4):
            a=[17,36,14,33][i];u=a+gait*(-1 if i in (0,3) else 1);v=56-[0,1,3,1,0,0][(f+i*3)%6]
            path=[(a,y),(a+(u-a)//2-2,46),(u,v-2)]
            line(path,ink,5);line(path,blue if i<2 else ice,3);line([(u-1,v),(u+3,v)],ink,3)
        poly([(14,y),(5,y-8),(6,y-1),(12,y+4)],snow)
        oval(25,y,17,9,ice);oval(24,y-3,15,6,blue,None)
        for a in range(14,32,5):oval(a,y-4+(a%3),1,1,snow,None)
        poly([(30,y+6),(36,y-13),(46,y-14),(41,y+1),(36,y+7)],ice)
        line([(38,y-10),(36,y-2),(33,y+3)],snow,3)
        for a in [38,46]:
            path=[(a,y-14),(a-6,y-21),(a-7,y-29)]
            line(path,ink,4);line(path,cream,2);line([(a-6,y-22),(a-12,y-26)],gold);line([(a-6,y-23),(a-3,y-28)],gold)
        poly([(41,y-13),(28,y-19),(32,y-12)],snow)
        oval(x,y-12,8,7,ice);oval(51,y-9,6,4,snow);eye(46,y-13);oval(56,y-10,2,1,ink)
    elif row==2:
        y=40-[0,2,6,8,4,1][f];h=[1,-9,-20,-12,4,10][f]
        for a in [30,37]:line([(a,y+7),(a-2,y+14),(a+3,y+14)],gold)
        for j in [0,6]:poly([(25,y),(6,y-6+j+gait),(11,y+4+j),(24,y+6)],'#c74468')
        oval(32,y,14,11,rose);oval(37,y+3,9,7,cream,None)
        poly([(42,y-10),(33,y-21),(44,y-16),(43,y-20),(50,y-13)],rose)
        oval(44,y-8,10,9,rose);oval(47,y-5,6,5,'#ffe6f3',None);eye(47,y-9)
        poly([(53,y-9),(61,y-6),(53,y-4)],gold)
        for i,c in enumerate(['#813451','#d54d79','#ffafbf']):
            poly([(36,y),(15+i*3,y+h-5-i*2),(15+i*3,y+h+5),(22+i*2,y+5),(30,y+6)],c)
        line([(32,y+2),(25,y+h//2)],snow)
    else:
        y=43+[0,1,2,0,-1,-2][f];x=46+gait//2
        poly([(26,y-4),(11,y+4),(3,y+[0,3,4,2,-3,-4][f]),(7,y+7),(22,y+9)],dark)
        for a in [23,39]:
            u=a+(gait if a==23 else -gait);line([(a,y),(u,54),(u+4,55)],ink,6);line([(a,y),(u,53),(u+3,54)],dark,4)
        oval(30,y,15,9,fur);oval(33,y+3,11,5,cream,None)
        for a in [x-8,x+6]:oval(a,y-11,4,4,dark)
        oval(x,y-5,11,10,fur);oval(x+2,y-2,9,6,cream,None)
        eye(x-2,y-7);eye(x+7,y-7);oval(x+3,y-3,2,1,ink)
        for j in [0,3]:line([(x-3,y-2+j),(x-11,y-4+2*j)],snow,1)
    return im

sheet=Image.new('RGBA',(384,256));frames=[]
for f in range(6):
    demo=Image.new('RGB',(272,68),'#28354b')
    for row in range(4):
        tile=frame(row,f);sheet.paste(tile,(f*64,row*64));demo.paste(tile,(2+68*row,2),tile)
    frames.append(demo.resize((816,204),Image.Resampling.NEAREST))
sheet.save(ROOT/'assets/foragers.png')
(ROOT/'target').mkdir(exist_ok=True)
frames[0].save(ROOT/'target/foragers89.gif',save_all=True,append_images=frames[1:],loop=0,duration=145)
