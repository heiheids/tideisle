"""0.5 的独立像素图集，单元 32×32，起始编号 222。"""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter
from math import sin,cos
ink='#132536'
sun='#ffd77a'
white='#fcf6d4'
wood='#a35b46'
metal=['#e78854','#83b9d1','#d4af5e','#5be0bd','#bf83fc']
atlas=Image.new('RGBA',(256,256))
for i in range(222,279):
    im=Image.new('RGBA',(32,32))
    d=ImageDraw.Draw(im)
    def box(p,c): d.rectangle(p,c,ink)
    def poly(p,c):d.polygon(p,c,ink)
    def line(p,c,w=1):d.line(p,c,w)
    def gem(x,y,c):
        poly([x,y-5,x+4,y,x,y+5,x-4,y],c)
        line([x,y-3,x-2,y],white)
    if i<242:
        k=(i-222)%4
        c=metal[(i-222)//4]
        if k==3:
            line([4,7,24,27],white)
            line([4,7,16,4,26,14,24,27],ink,6)
            line([4,7,16,4,26,14,24,27],c,3)
            line([5,25,24,6],sun,2)
            gem(24,6,c)
        else:
            line([5,26,22,9],ink,6)
            line([5,26,22,9],wood,3)
            if k==0:
                poly([9,18,23,4,28,3,27,10,14,23],c)
                line([12,17,24,5],white,2)
                line([6,15,17,26],ink,5)
                line([6,15,17,26],sun,2)
                gem(11,20,c)
            elif k==1:
                poly([16,10,28,3,21,15,16,16],c)
                line([17,12,26,5],white)
                line([12,14,17,19],sun,2)
                line([12,15,4,14],c,3)
            else:
                poly([9,9,16,2,29,15,22,22],c)
                line([11,9,16,4,26,14],white,2)
                gem(18,12,sun)
    elif i<250 or i>=275:
        c=metal[0 if i<246 else 3 if i<250 else 4]
        k=(i-(242 if i<250 else 275))%4
        if k==0:
            poly([5,24,5,11,12,5,20,5,26,11,26,24,22,26,21,17,11,17,10,26],c)
            box([7,13,24,17],ink)
            line([8,12,12,7,18,7],white,2)
        if k==1:
            poly([4,8,11,5,16,10,21,5,28,8,29,14,24,17,23,26,9,26,8,17,3,14],c)
            line([8,12,16,19,24,12],white)
        if k==2:poly([7,5,24,5,26,27,18,27,15,15,13,27,5,27],c)
        if k==3:
            for x,y in [(5,4),(13,10)]:poly([x,y,x+9,y,x+9,y+10,x+15,y+13,x+15,y+17,x,y+17],c)
        gem(16,12,sun)
    elif i<256:
        c=[wood,'#8898aa']+metal
        for y in [5,12,19]:
            box([3,y,28,y+7],c[i-250])
            line([5,y+1,24,y+1],white)
            d.point([7,y+4],ink)
    elif i<264:
        c=[metal[1],'#9a9ca1',wood,'#989394',metal[1],wood,metal[1],metal[3]][i-256]
        if i<258:
            for y in [11,19]:box([3,y,28,y+4],c)
            for x in [5,22]:box([x,5,x+4,26],c)
        elif i<261:
            for y in [6,13,20]:
                box([3,y,28,y+7],c)
                line([5,y+1,27,y+1],white)
                x=9 if y==13 else 19
                line([x,y,x,y+6],ink)
        else:
            for x in [5,12,19]:box([x,5,x+7,27],c)
            for y in [8,22]:box([4,y,27,y+3],ink)
            gem(21,16,sun)
    elif i<268:
        box([13,14,18,27],wood)
        if i==264:
            poly([16,2,24,12,20,18,11,18,8,10,13,12],'#fd7245')
            gem(16,12,sun)
        else:
            c=metal[i-265]
            box([8,6,23,20],c)
            poly([4,8,15,2,27,8],c)
            box([6,20,25,22],c)
            gem(16,14,[sun,white,'#acfffa'][i-265])
    elif i==268:
        for j in range(3):
            x=8+j*7
            line([x,26,x+3,20,x-2,10,x+1,5+j],['#61a450','#45cd91','#96ce64'][j],5)
    elif i==270:
        for x,y in [(9,18),(22,19),(16,12)]:gem(x,y,white)
    elif i==274:
        poly([5,10,16,3,27,10,25,24,15,28,6,23],'#7060af')
        gem(16,15,'#63fbea')
        line([9,12,10,20,16,23,22,20,23,12],white)
    else:
        c={269:'#dfa696',271:'#79f8cc',272:'#9ecbff',273:'#f3a6ea'}[i]
        for j in range(7):
            a=(j-3)*0.33
            x,y=16+int(sin(a)*12),23-int(cos(a)*16)
            d.ellipse([x-3,y-4,x+3,y+3],c,ink)
            line([x,y,16,25],c,5)
            line([x,y,16,25],white)
        box([12,23,20,26],c)
        if i>=272:gem(16,17,sun)
    edge=Image.new('RGBA',im.size,ink)
    edge.putalpha(im.getchannel('A').filter(ImageFilter.MaxFilter(3)))
    edge.alpha_composite(im)
    atlas.alpha_composite(edge,((i-222)%8*32,(i-222)//8*32))
atlas.save(Path(__file__).resolve().parents[1]/'assets'/'extra.png')
