"""雪原猎手，朝右。腿按移动距离驱动，动作行与 frostwing 相同。"""
from pathlib import Path
from PIL import Image,ImageDraw
root=Path(__file__).resolve().parents[1]

def frame(bear,row,f):
    im=Image.new('RGBA',(64,64));d=ImageDraw.Draw(im)
    ink='#141c38';dark='#374f7b';mid='#7b9ac4';pale='#c4e0f6';white='#f6ffff'
    def oval(x,y,w,h,c,b=ink):d.ellipse((x-w,y-h,x+w,y+h),c,b)
    def poly(ps,c,b=ink):d.polygon(ps,c,b)
    def line(ps,c,w=1):d.line(ps,c,w)
    # 重心、颈部前伸与张口分开，受创时退缩，蓄力压低肩胛。
    dy=([0,-1,-2,0,-1,-2],[0,1,2,3,4,5],[-4,-5,-2,1,2,0],[1,3,4,3,2,0])[row][f]
    lean=([0,1,0,0,-1,0],[0,-1,-2,-3,-4,-5],[2,4,4,3,2,1],[-4,-6,-5,-3,-2,-1])[row][f]
    jaw=([0]*6,[0,1,1,2,3,4],[5,5,4,2,1,0],[2,1,0,0,0,0])[row][f]
    y=(34 if bear else 38)+dy; x=29+lean//2
    hide=white if bear else mid
    if bear:oval(x-17,y-1,5,5,pale)
    else:
        tip=44+([0,-3,-6,-4,-2,1][f] if not row else -f)
        poly([(x-10,y-6),(8,y-4),(2,tip),(7,tip+3),(13,y+4),(x-9,y+2)],dark)
        line([(4,tip),(9,y-2),(14,y-4)],pale,2)
    def leg(front,far):
        a=x+(10 if front else -10)+(3 if far else -1)
        step=([0,4,4,0,-4,-4][f] if row==0 else lean)*(1 if front!=far else -1)
        lift=([0,1,3,4,1,0][(f+3*(front!=far))%6] if not row else 0)
        if row==2 and front:lift=[6,11,8,4,1,0][f];step+=3
        foot=56-lift-int(far)*2;u=a+step;w=5 if bear else 3
        shade=dark if far else mid
        poly([(a-w,y),(a+w,y),(u+w-1,foot-4),(u-w,foot-2)],shade)
        oval(u+1,foot-2,w+1,3,shade)
        if not far:
            line([(a+2,y+2),(u+1,foot-5),(u+4,foot-3)],pale,3)
            for j in [0,3]:line([(u+j,foot-2),(u+j+1,foot)],ink)
    leg(False,True);leg(True,True)
    oval(x,y,18 if bear else 15,13 if bear else 9,pale)
    oval(x+7,y-5,13 if bear else 10,14 if bear else 9,hide)
    leg(False,False);leg(True,False)
    oval(x-10,y+1,8 if bear else 6,8,hide,None)
    for i in range(4):
        a=x-13+i*5;v=y-(10 if bear else 7)-i
        poly([(a-2,v+1),(a+6,v-1),(a+1,v+6),(a+1,v+3),(a-2,v+5)],hide,None)
        line([(a-1,v+1),(a+4,v)],white)
    # 颈部披毛，熊为圆耳厚掌，狼为尖耳蓝黑背毛。
    h=45+lean;k=y-(9 if bear else 8)+dy//2
    poly([(h-5,k-8),(h-17,k+2),(h-12,k+1),(h-15,k+9),(h-10,k+6),(h-9,k+15),(h,k+10),(h+6,k)],pale)
    line([(h-14,k+2),(h-6,k-3),(h-10,k+6),(h-3,k+2)],white,2)
    for a in (h+3,h-6):
        if bear:oval(a,k-7,4,5,pale);oval(a,k-7,2,3,dark)
        else:poly([(a-3,k-3),(a-4,k-15),(a+5,k-5)],mid);line([(a-2,k-10),(a,k-6)],dark,2)
    oval(h,k,9,9 if bear else 7,hide)
    poly([(h-6,k+2),(h+6,k),(h+11,k+4),(h+10,k+7+jaw),(h,k+9)],pale)
    poly([(h,k+4),(h+10,k+4),(h+9,k+5+jaw)],'#922344')
    if jaw:poly([(h+5,k+4),(h+7,k+4),(h+6,k+5+jaw//2)],white,None)
    line([(h+2,k+2),(h+10,k+2)],white,3);oval(h+10,k+1,2,2,ink)
    line([(h-4,k-4),(h+4,k-1),(h+6,k-3)],dark,3)
    line([(h+1,k-2),(h+4,k-1)],ink,3);d.point((h+3,k-2),'#ffad33' if bear else '#7effff')
    if row==1:
        line([(h+2,k-2),(h+3+f,k-2)],'#8dffff',2)
    return im

frames=[]
for n,name in enumerate(['snowfang','alpine']):
    sheet=Image.new('RGBA',(384,256))
    for i in range(24):
        tile=frame(n,i//6,i%6);sheet.paste(tile,(i%6*64,i//6*64))
        if not n:frames.append(Image.new('RGB',(144,64),'#243146'))
        frames[i].paste(tile,(4+n*72,0),tile)
    sheet.save(root/'assets'/f'{name}.png')
frames=[p.resize((576,256),Image.Resampling.NEAREST) for p in frames]
(root/'target').mkdir(exist_ok=True)
frames[0].save(root/'target/pack86.gif',save_all=True,append_images=frames[1:],loop=0,duration=[115]*6+[145]*6+[70]*12)
