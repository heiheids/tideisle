"""六套防具，按成长顺序排列，每行头、胸、腿、脚。离线生成，不依赖游戏随机数。"""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter

# 暗面、基色、亮面、反光、镶边、嵌石
PALETTES = [
    '552538 975033 c87942 ffc984 ecb568 67dbaf',
    '652843 ac4934 ea8140 ffdf90 ffc658 43efc2',
    '283451 506282 92aec8 f1ffff d0e8f6 ff704a',
    '263876 3564a4 59bddd ddffff 84fff4 be78ff',
    '303356 496264 6faca0 d6ffdc ffd365 ff7951',
    '381e67 6340a1 b277ec ffdfff ffcc61 49ffff',
]
INK = '#160f28'


def icon(tier, slot):
    im = Image.new('RGBA', (96, 96))
    d = ImageDraw.Draw(im)
    dark, base, lit, white, trim, gem = ['#'+v for v in PALETTES[tier].split()]
    def poly(points, color, border=INK):
        d.polygon(points, fill=color, outline=border, width=2)
    def line(points, color, w=2):
        d.line(points, fill=color, width=w, joint='curve')
    def stud(x, y, r=3):
        d.ellipse((x-r,y-r,x+r,y+r), trim, INK)
        d.point((x-1,y-1), '#fffce3')
    def jewel(x,y,r):
        for size,c in [(r+3,trim),(r,gem)]:
            poly([(x,y-size-2),(x+size,y),(x,y+size+2),(x-size,y)],c)
        line([(x-2,y),(x,y-r+2),(x+1,y-1)],'#ffffff')
    def pair(points, color, border=INK):
        for s in (1,-1):
            poly([(48+s*(x-48),y) for x,y in points], color, border)
    def wing(x,y):
        # 高阶套装采用分叉鳍、鎏金羽翼和星芒三种轮廓。
        for i in range(tier-2):
            a,b=x-i*3,y+i*7
            pair([(a,b+12),(a+6,b-5),(a+17,b-15+i*2),(a+13,b+3),(a+3,b+14)],trim)
            pair([(a+4,b+7),(a+14,b-9+i*2),(a+10,b+1)],lit,None)
    if slot==0:
        if tier in (1,2):
            poly([(38,31),(39,16),(50,6),(73,9),(83,27),(64,17),(56,28)],gem)
            line([(44,16),(52,10),(68,12)],white)
        d.ellipse((16,17,80,80),base,INK,3)
        d.pieslice((20,20,76,77),185,268,lit)
        d.arc((24,23,72,71),195,247,white,3)
        poly([(18,46),(78,46),(75,75),(48,87),(21,75)],INK)
        pair([(17,43),(32,49),(35,71),(26,82),(16,72)],base)
        pair([(18,53),(22,56),(26,76),(20,70)],lit,None)
        pair([(14,40),(48,34),(48,49),(15,53)],trim)
        pair([(19,43),(45,38),(45,41),(19,46)],white,None)
        if tier==0:
            line([(48,19),(48,35)],dark,6)
            for y in range(21,35,5):line([(45,y),(51,y)],white)
            for x in (22,31,40,56,65,74):stud(x,45,2)
            im=im.crop((0,0,96,80)).crop((0,0,96,96))
        else:
            pair([(30,57),(44,60),(44,64),(34,62)],gem,None)
            poly([(31,67),(48,59),(65,67),(61,80),(48,89),(35,80)],base)
            poly([(48,64),(60,69),(58,78),(48,85)],dark,None)
            for x in (39,44,52,57):line([(x,69),(x,77)],INK)
            poly([(41,22),(48,14),(55,22),(53,57),(48,66),(43,57)],trim)
            jewel(48,39,6)
            if tier>=3:wing(67,28)
    elif slot==1:
        pair([(39,19),(20,15),(9,25),(6,43),(25,48),(33,40)],base)
        pair([(10,36),(14,24),(25,19),(31,25),(17,29)],lit,None)
        pair([(7,38),(27,41),(25,48),(6,43)],trim)
        if tier>=3:wing(70,22)
        poly([(21,25),(32,13),(64,13),(75,25),(68,60),(75,78),(48,87),(21,78),(28,60)],dark)
        for y in (61,50,39):
            pair([(26,y),(48,y+5),(48,y+21),(27,y+13)],base)
            pair([(28,y+9),(48,y+16),(48,y+19),(28,y+12)],lit,None)
        pair([(23,25),(29,15),(48,30),(48,55),(26,46)],base)
        pair([(26,26),(30,20),(46,32),(46,43),(29,37)],lit,None)
        pair([(28,29),(31,23),(41,31),(31,28)],white,None)
        poly([(27,14),(33,10),(63,10),(69,14),(48,35)],trim)
        poly([(34,13),(62,13),(48,26)],INK)
        poly([(24,64),(48,69),(72,64),(73,74),(48,80),(23,74)],'#553036')
        for x in (30,37,59,66):stud(x,71,2)
        if tier==0:
            poly([(60,21),(67,25),(35,66),(28,63)],dark)
            line([(63,26),(32,63)],trim)
        else:jewel(48,39,7)
        stud(48,74,6)
    elif slot==2:
        poly([(19,11),(77,11),(80,33),(73,80),(54,86),(48,41),(42,86),(23,80),(16,33)],dark)
        for y in (55,36,18):
            pair([(19,y),(45,y+3),(42,y+25),(28,y+29),(21,y+22)],base)
            pair([(22,y+3),(38,y+6),(29,y+10),(27,y+22)],lit,None)
            pair([(21,y+2),(44,y+5),(43,y+9),(21,y+6)],trim)
        pair([(17,48),(30,40),(45,49),(41,62),(30,69),(19,59)],lit)
        pair([(30,44),(42,50),(38,60),(30,65)],base,None)
        pair([(21,50),(29,44),(29,48),(22,54)],white,None)
        if tier>=3:wing(68,40)
        poly([(18,10),(78,10),(77,23),(48,29),(19,23)],'#673844')
        line([(21,13),(74,13)],trim)
        for x in (25,34,62,71): stud(x,19)
        jewel(48,21,5)
        if tier>=4:
            for x in (30,66):jewel(x,54,4)
    else:
        for x,y in [(44,10),(6,20)]:
            def boot(points,color,border=INK):poly([(x+a,y+b) for a,b in points],color,border)
            boot([(11,2),(40,1),(37,39),(41,58),(32,65),(3,65),(0,55),(6,45),(14,39)],dark)
            boot([(10,4),(40,3),(35,43),(19,48),(13,37)],base)
            boot([(16,8),(26,10),(20,39),(17,36)],lit,None)
            for k in range(1+int(tier>=2)):
                b=k*12
                boot([(8,b),(42,b),(41,b+10),(25,b+15),(9,b+10)],trim)
                boot([(12,b+3),(37,b+3),(23,b+7),(12,b+6)],white,None)
            boot([(2,54),(13,42),(26,40),(37,45),(39,55),(29,60),(2,60)],base)
            boot([(3,53),(12,44),(21,44),(26,57),(3,59)],lit)
            line([(x+7,y+52),(x+13,y+47),(x+17,y+47)],white)
            line([(x+5,y+62),(x+30,y+62)],trim)
            if tier>=3:
                boot([(26,34),(42,18),(44,32),(33,44)],trim)
                jewel(x+27,y+34,4)
            else:stud(x+28,y+35,4)
    # 套装识别细节在小图下也应保留：铁甲条栅、合金铆钉、星陨冠饰。
    if tier==2:
        if slot==0:
            pair([(12,37),(16,27),(28,33),(32,43),(16,46)],lit)
            for x in (20,76):stud(x,37)
        if slot==1:
            for y in (49,55,61):line([(31,y),(48,y+5),(65,y)],lit)
        if slot==2:
            for x in (30,66):
                for y in (49,54,59):line([(x-5,y),(x+5,y)],dark)
    if tier==4 and slot==1:
        for x in (18,78):stud(x,31,5)
        pair([(25,52),(42,60),(46,65),(27,60)],trim)
    if tier==5:
        if slot in (0,1):
            y=8 if slot==0 else 9
            pair([(27,y+2),(43,y+16),(48,y-3),(48,y+27),(32,y+19)],trim)
            jewel(48,y+12,6)
        for x,y in [[(11,49),(85,49)],[(13,55),(83,55)],[(12,69),(84,69)],[(12,45),(49,37)]][slot]:
            poly([(x,y-8),(x+2,y-2),(x+6,y),(x+2,y+2),(x,y+8),(x-2,y+2),(x-6,y),(x-2,y-2)],white,None)
    edge=Image.new('RGBA',im.size,INK)
    edge.putalpha(im.getchannel('A').filter(ImageFilter.MaxFilter(5)))
    edge.alpha_composite(im)
    assert all(2<=n<=94 for n in edge.getbbox()), (tier,slot,edge.getbbox())
    return edge


if __name__=='__main__':
    sheet=Image.new('RGBA',(384,576))
    for t in range(6):
        for k in range(4):
            tile=icon(t,k)
            sheet.paste(tile,(96*k,96*t),tile)
    sheet.save(Path(__file__).resolve().parents[1]/'assets'/'armor.png')
