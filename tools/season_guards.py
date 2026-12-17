"""季节守卫：悬浮冰核与樱铃花灵。行序同 frostwing::pose，朝正面。"""
from pathlib import Path
from math import cos,sin,pi
from PIL import Image,ImageDraw
root=Path(__file__).resolve().parents[1]

def frame(rose,row,f):
    img=Image.new('RGBA',(64,64)); d=ImageDraw.Draw(img)
    ink='#291635' if rose else '#101934'
    def poly(p,c):d.polygon(p,c,ink)
    def line(p,c,w=1):d.line(p,c,w)
    def orb(x,y,r,h,c):d.ellipse((x-r,y-h,x+r,y+h),c,ink)
    # 聚能抬升，释放下沉，受击时左右偏转，不依赖世界速度。
    y=([32,30,29,30,32,34],[32,31,30,29,28,27],[29,34,38,37,35,33],[35,37,36,34,32,31])[row][f]
    x=32+([-4,-3,-2,1,2,0][f] if row==3 else 0)
    spread=([1,2,3,2,1,0],[1,0,-1,-2,-3,-4],[3,6,5,4,2,0],[-2,-3,-1,0,1,0])[row][f]
    glow='#ffe98f' if rose else '#8cffff'
    def blade(a,b,dx,dy,w,palette):
        length=(dx*dx+dy*dy)**.5
        u,v=round(w*dy/length),round(-w*dx/length)
        mid=(a+dx//2,b+dy//2);l=(mid[0]+u,mid[1]+v);r=(mid[0]-u,mid[1]-v);tip=(a+dx,b+dy)
        poly([(a,b),l,tip,r],palette[0]);d.polygon([(a,b),l,tip,mid],palette[1]);line([l,tip,mid],palette[2])
    ice=['#2a4f97','#4ab6e8','#d6ffff'];leaf=['#185069','#379e88','#92e1ac'];pink=['#9d245c','#fb6889','#ffdecc']
    if rose:
        for s in (-1,1):
            blade(x,y+4,s*(18+spread),12,6,leaf)
            blade(x,y+4,s*8,19,6,pink)
            blade(x+s*7,y,s*(14+spread),-11-spread,6,pink)
        orb(x,y+4,10,12,'#612349');orb(x,y+11,6,5,'#e88c36');line([(x-4,y+10),(x+4,y+10)],glow,2)
        orb(x,y-3,13,11,'#3c173c');orb(x,y-1,10,8,'#692452')
        for j in range(7):
            a=pi*(.92+j*.193)+spread*.034
            blade(x,y-8,round(cos(a)*17),round(sin(a)*13),5,pink)
        orb(x,y-10,5,4,'#ffc14c');orb(x,y-11,2,2,'#fff4c1')
        for s in (-1,1):
            orb(x+s*5,y,2,3,glow);line([(x+s*7,y+3),(x+s*9,y+2)],'#ff7391')
    else:
        for s in (-1,1):
            blade(x+s*6,y+4,s*8,-20,6,ice)
            a=x+s*(17+spread);b=y+spread
            orb(a,b,6,9,'#263969');blade(a,b+8,s*2,-18,6,ice)
            blade(x,y+3,s*10,17,5,ice)
        poly([(x-15,y-7),(x,y-15),(x+15,y-7),(x+12,y+8),(x,y+16),(x-12,y+8)],'#243966')
        for s in (-1,1):
            blade(x,y+5,s*14,-11,5,ice)
            line([(x+s*10,y+6),(x,y+13)],'#5486bd',2)
        blade(x,y-6,0,-15,6,ice);orb(x,y+1,7,7,'#111936');orb(x,y+1,4,5,glow);orb(x,y+1,1,3,'#2c5597')
    for j in range(3):
        a=(f*.89+j*2*pi/3);r=22+spread//2
        px=x+round(r*cos(a));py=y+round(17*sin(a));k=1+(f//2 if row==1 else 0)
        line([(px-k,py),(px+k,py)],glow);line([(px,py-k),(px,py+k)],glow);d.point((px,py),'white')
    return img

preview=[]
for n,name in enumerate(['sentinel','petal']):
    sheet=Image.new('RGBA',(384,256))
    for i in range(24):sheet.paste(frame(n,i//6,i%6),(i%6*64,i//6*64))
    sheet.save(root/'assets'/f'{name}.png')
    preview.append(sheet)
frames=[]
for i in range(24):
    canvas=Image.new('RGB',(144,72),'#243249')
    for n,sheet in enumerate(preview):
        a,b=i%6*64,i//6*64;part=sheet.crop((a,b,a+64,b+64));canvas.paste(part,(4+72*n,4),part)
    frames.append(canvas.resize((576,288),Image.Resampling.NEAREST))
(root/'target').mkdir(exist_ok=True)
frames[0].save(root/'target/guards84.gif',save_all=True,append_images=frames[1:],loop=0,duration=[140]*6+[160]*6+[65]*12)
