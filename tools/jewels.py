"""原创建模饰品，按 27–29 的存档顺序排列。Pillow 离线绘制，不改基础图集。"""
from pathlib import Path
from math import sin, cos, pi
from PIL import Image, ImageDraw, ImageFilter
root = Path(__file__).resolve().parents[1]
ink='#141829'
cream='#fff9c0'
gold='#ffbb48'

def poly(points, color):
    d.polygon(points, color)

def gem(x,y,w,h,palette):
    # 八角切面：中心台面、冠部折射、高光。
    def ring(s):
        return [(x+round(w*s*cos(a*pi/4)), y+round(h*s*sin(a*pi/4))) for a in range(8)]
    rim,table=ring(1),ring(.56)
    poly(ring(1.12), ink)
    for j,k in enumerate([1,3,2,1,4,5,3,2]):
        poly([rim[j-1],rim[j],table[j],table[j-1]],palette[k])
    poly(table,palette[0]);poly([table[3],table[5],table[6],table[7]],palette[3]);d.line([rim[4],rim[5],rim[6]],'white',2)
    d.rectangle((x-w//2,y-h//2,x-w//2+3,y-h//2+3),'white')

def star(x,y):
    poly([(x,y-7),(x+2,y-2),(x+6,y),(x+2,y+2),(x,y+7),(x-2,y+2),(x-6,y),(x-2,y-2)],cream)

def braid():
    for j in range(37):
        a=pi*.5+j*pi/18; x=round(47+30*cos(a));y=round(34+21*sin(a))
        d.ellipse((x-6,y-6,x+6,y+6),'#64372d');d.ellipse((x-4,y-5,x+4,y+3),'#d89549');d.line((x-3,y,x,y-4,x+2,y-4),cream,2)
    for s in [-1,1]:
        def leaf(points,k): poly([(48+s*x,y) for x,y in points],k)
        leaf([(4,57),(18,42),(36,43),(30,59),(12,66)],'#174b40');leaf([(4,57),(21,44),(34,44),(20,54)],'#91d968');leaf([(5,58),(31,48),(22,58)],'#39a764')
        leaf([(3,66),(13,62),(22,80),(15,78),(14,85)],'#b54b30');leaf([(5,67),(11,65),(17,79)],'#ff9655')
    for radius,k in [(19,'#5e332c'),(17,'#eaa749'),(14,'#854627')]:d.ellipse((48-radius,63-radius,48+radius,63+radius),k)
    gem(48,63,12,14,['#1ed296','#115467','#008a73','#66ffbd','#d0ffa6','#fcffd0'])
    star(69,22)

def silver():
    # 戒圈内孔保持透明；分层偏心椭圆表现内壁厚度。
    for x,y,r,k in [(46,55,32,'#354062'),(45,53,30,'#9eb3de'),(44,51,29,'#f6ffff'),(45,52,26,'#7287b4'),(47,52,23,'#303f69'),(46,54,21,'#b2dbfe'),(45,56,19,(0,0,0,0))]:
        d.ellipse((x-r,y-r,x+r,y+r),k)
    d.arc((17,24,73,80),118,184,'#ffffff',4);d.arc((19,26,75,82),20,96,'#cce9ff',3)
    for x,y in [(28,37),(35,31),(72,44),(73,53)]:
        d.ellipse((x-6,y-6,x+6,y+6),'#394770');d.ellipse((x-4,y-5,x+4,y+3),'#f6ffff');d.ellipse((x-2,y-2,x+2,y+2),'#6893cb')
    gem(55,28,22,18,['#2784ed','#23277a','#3946b9','#52e0ff','#afffff','#faffff'])
    for x,y in [(39,17),(69,15),(42,41),(71,39)]:
        d.ellipse((x-4,y-4,x+4,y+4),'#67709c');d.ellipse((x-3,y-4,x+2,y+1),'white')
    star(23,20);star(78,65)

def pendant():
    for side in [-1,1]:
        for j in range(7):
            x=48+side*(6-j)*5;y=14+j*4
            d.ellipse((x-6,y-6,x+6,y+6),outline='#87391f',width=4);d.arc((x-5,y-5,x+5,y+5),85,345,gold,3);d.arc((x-5,y-5,x+5,y+5),165,260,cream,2)
    for w,h,k in [(31,32,'#713033'),(28,30,gold),(24,28,'#aa5128'),(21,26,cream)]:
        poly([(48,56-h),(48+w,51),(48,56+h),(48-w,51)],k)
    gem(48,55,17,23,['#ee5265','#661c54','#ad2454','#ff9d63','#ffd379','#fff3bd'])
    for x in [21,75]:
        d.ellipse((x-5,46,x+5,56),'#a4572a');d.ellipse((x-3,47,x+3,53),cream)
    star(72,33)

sheet=Image.new('RGBA',(288,96))
for i,paint in enumerate([braid,silver,pendant]):
    im=Image.new('RGBA',(96,96));d=ImageDraw.Draw(im);paint()
    under=Image.new('RGBA',im.size,ink);under.putalpha(im.getchannel('A').filter(ImageFilter.MaxFilter(5)));under.alpha_composite(im)
    x,y,r,b=under.getbbox();assert min(x,y,96-r,96-b)>=3
    sheet.paste(under,(96*i,0))
sheet.save(root/'assets/jewels.png')
