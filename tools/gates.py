"""遗迹拱门。每格 96x96，门槛 (48,84)，上排入口、下排归途。"""
from pathlib import Path
from math import sin,cos,pi
from PIL import Image,ImageDraw

INK='#10152a'

def gate(b,back):
    im=Image.new('RGBA',(96,96));d=ImageDraw.Draw(im)
    shadow,mid,light,rim,glow=['#'+h for h in ['653636 a95532 d88747 ffd485 44fff2','163039 265453 44846e 95d580 54ffc9','311e37 56334b 865058 d78b63 ff6827','233257 40588a 6998bc dbffff 69eaff'][b].split()]
    if back:glow='#ffcd54'
    def block(x,y,w,h):
        d.rectangle((x,y,x+w,y+h),shadow,INK);d.rectangle((x+2,y+1,x+w-3,y+h-3),mid)
        d.line((x+1,y+h-2,x+1,y+1,x+w-2,y+1),light,2);d.line((x+2,y+1,x+w//2,y+1),rim)
    def jewel(x,y,w,h):
        d.polygon([(x,y-h),(x+w,y),(x,y+h),(x-w,y)],glow,INK);d.line((x,y-h+2,x-2,y,x,y+2),'#ffffff')
    d.ellipse((15,12,81,79),INK);d.rectangle((16,41,80,84),INK)
    for i in range(5):
        col=[shadow,mid,glow,shadow,'#182239'][i];d.rounded_rectangle((21+i,21+i,75-i,101-i),27-i,col)
    d.rectangle((15,84,81,96),(0,0,0,0));block(10,79,76,7);block(6,85,84,6)
    for i in range(11):
        def xy(k,r):return (round(48+cos(k*pi/11)*r),round(47-sin(k*pi/11)*r))
        d.polygon([xy(i,24),xy(i,36),xy(i+1,36),xy(i+1,24)],shadow,INK)
        d.polygon([xy(i+.1,26),xy(i+.1,35),xy(i+.9,35),xy(i+.9,26)],mid);d.line([xy(i+.1,35),xy(i+.9,35)],rim,2)
    for s in [-1,1]:
        x=48+30*s
        for i in range(3):block(x-7,46+i*11,14,11)
        for y in [40,74]:block(x-10,y,20,6)
        jewel(x,57,5,9)
        if b==0:
            block(x-9,31,18,8);d.polygon([(x-8,31),(x,13),(x+8,31)],light,INK);d.line((x,17,x,29),rim,2)
        if b==1:
            for a in [0,7,14,21]:
                p=(x-s*a,38-a);d.line([p,(p[0]+s*4,p[1]+13),(p[0],p[1]+24)],shadow,3)
                for j in range(3):
                    u=p[0]+s*4;v=p[1]+j*8;d.polygon([(u,v),(u+s*7,v-6),(u+s*5,v+1),(u,v+3)],'#66b754',INK)
            d.line([(x,64),(x+s*6,76),(x+s*14,84)],'#7c4427',5)
        if b==2:
            for j in range(2):
                u=x+s*(4+j*4);v=37+j*7;d.polygon([(u-6,v),(u+s*5,v-22),(u+6,v)],mid,INK);d.line((u,v-2,u+s*3,v-15),glow,2)
        if b==3:
            for j in range(4):
                u=x+j*5-9;d.polygon([(u,40),(u+4,40),(u+1,48+j%2*4)],rim);d.ellipse((u-2,37,u+5,42),rim)
    jewel(48,17,10,14)
    for y in [43,51]:
        dy=-5 if back else 5;d.line([(41,y),(48,y+dy),(55,y)],glow,2)
    return im

if __name__=='__main__':
    out=Image.new('RGBA',(384,192))
    for b in range(4):
        for j in range(2):out.paste(gate(b,j),(b*96,j*96))
    out.save(Path(__file__).resolve().parents[1]/'assets'/'gates.png')
