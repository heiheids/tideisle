"""橡胶树沿用早期乔木的左上光、树皮和簇叶画法。根心 (48,106)。
横向两种树姿，纵向幼树、割后、可割三态。状态变化只替换割口和接胶杯。
"""
from random import Random
from pathlib import Path
from PIL import Image,ImageDraw,ImageFilter

def rubber(v,state):
    im=Image.new('RGBA',(96,112))
    d=ImageDraw.Draw(im)
    rng=Random(409+v)
    pick=rng.randint
    wood='#382236 #5d3028 #88402a #b66337 #ed9b51'.split()
    c='#142e37 #154e3b #1c693b #2a803b #4c9d39 #7dbd38 #b1d547 #e1f365 #fff8c4'.split()
    def branch(path,w):
        for j,off in enumerate([0,-1,-1,-2,-3]):
            d.line([(x+off,y) for x,y in path],wood[j],max(1,w-j*3),joint='curve')
    # 根部向两侧展开，树干保留割胶位置。
    lean=1-2*v
    for k in [-1,1]:
        branch([(48,92),(48+k*6,99),(48+k*16,105)],7)
        branch([(47,95),(48+k*3,103),(48+k*8,107)],5)
        branch([(48,83),(48+k*16,65),(48+k*21,43)],9)
    branch([(48,102),(48,82),(48+lean*3,65),(48-lean*4,39)],14)
    for x,y in [(44,89),(51,96),(49,74),(44,83),(47,97)]:
        d.line((x,y,x-1,y+4),wood[1])
    def crown(x,y,r,light):
        h=int(r*.71)
        d.ellipse((x-r,y-h,x+r,y+h),c[0])
        d.ellipse((x-r+1,y-h,x+r-1,y+h-3),c[1+light])
        for _ in range(37):
            a,b=pick(-r+1,r-1),pick(-h,h-1)
            if (a/r)**2+(b/h)**2>.95:continue
            tone=max(1,min(6,3+light-(a+b*2)//11+pick(-1,0)))
            u=x+a; z=y+b
            w=pick(4,7)
            # 向下垂的长叶、亮叶脉与细碎逆光边。
            s=-1 if a<0 else 1
            d.ellipse((u-w,z-3,u+w,z+4),c[tone-1])
            d.ellipse((u-w,z-4,u+w-1,z+2),c[tone])
            if pick(0,2)==0:
                d.line((u-s*5,z,u-s*2,z-3,u+s*2,z-2,u+s*5,z-4),c[tone+1],2)
                d.line((u-s*2,z-3,u-s*3,z-5),c[tone+1])
    for x,y,r,l in [(0,56,20,0),(20,51,16,0),(-20,50,17,0),(1,42,21,1),
                    (17,34,16,1),(-16,33,18,1),(-2,22,20,2)]:
        crown(48+x+lean*(56-y)//6,y+pick(-3,3),r,l)
    if state:
        d.line((42,76,47,79,54,81,56,83),wood[0],4)
        d.line((42,75,47,78,54,80,56,82),'#fac282',2)
        d.line((42,78,47,81,54,83),'#fff0c3')
        d.polygon([(49,88),(63,88),(61,95),(58,97),(52,96)],'#2a2331')
        d.polygon([(50,89),(62,89),(59,95),(53,95)],'#985133')
        d.line((51,89,53,94,55,95),'#ffc06a')
        d.ellipse((48,85,64,91),'#452b31')
        d.ellipse((50,86,62,89),'#fffdea' if state==2 else '#231a27')
        if state==2:
            d.line((56,82,56,86),'#fffdea',2)
            d.line((52,89,53,92),'#fffdea',2)
    result=Image.new('RGBA',im.size,'#162134')
    result.putalpha(im.getchannel('A').filter(ImageFilter.MaxFilter(3)))
    result.alpha_composite(im)
    return result

if __name__=='__main__':
    sheet=Image.new('RGBA',(192,336))
    for v in range(2):
        for state in range(3):sheet.paste(rubber(v,state),(v*96,state*112))
    sheet.save(Path(__file__).resolve().parents[1]/'assets'/'rubber.png')
