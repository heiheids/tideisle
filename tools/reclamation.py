"""Generate inventory cells 63, 285–291 in logical order (32px art at 3x)."""
from pathlib import Path
from PIL import Image, ImageDraw

INK = '#192639'
chart = Image.new('RGBA', (32 * 8, 32))

def tile(i):
    global d, im
    im = Image.new('RGBA', (32,32))
    d = ImageDraw.Draw(im)

def finish(i):
    chart.paste(im,(32*i,0))

def fill(i, dark, mid, light, accent):
    tile(i)
    d.polygon([(2,9),(15,3),(17,3),(29,9),(29,22),(16,29),(2,22)], INK)
    d.polygon([(4,12),(15,17),(15,26),(4,21)], mid)
    d.polygon([(17,17),(27,12),(27,21),(17,26)],dark)
    d.polygon([(4,10),(16,5),(27,10),(16,15)],light)
    d.line([(4,11),(16,16),(27,11)],accent)
    for x,y in [(8,10),(12,7),(16,11),(20,9),(13,12),(15,8)]:
        d.rectangle((x,y,x+2,y+1),mid)
        d.point((x,y),accent)
    for x,y in [(6,15),(10,19),(7,20),(12,22),(18,19),(22,21),(24,16)]:
        d.rectangle((x,y,x+1,y+1),dark if x<16 else mid)
    if i == 0:
        d.polygon([(13,11),(9,10),(7,6),(12,6),(16,10),(17,6),(23,3),(24,7),(19,10),(17,13)],'#254735')
        d.line([(10,7),(13,8),(15,11)],'#91cf39',2)
        d.line([(17,10),(20,6),(22,5)],'#cef666',2)
    elif i == 2:
        for x,y in [(9,9),(14,11),(16,6),(21,9),(6,15),(19,20)]:
            d.ellipse((x,y,x+3,y+2),'#625861'); d.line((x+1,y,x+2,y),'#f9ead6')
    else:
        d.line([(6,10),(11,11),(16,8),(24,10)],dark)
        d.line([(13,14),(16,8),(15,6)],dark)
        d.line([(16,21),(22,18),(22,15)],INK)
        d.line([(10,15),(10,19),(15,21)],dark)
    finish(i)

fill(0,'#65362e','#a35a36','#d48548','#ffc570')
fill(2,'#86604c','#c99356','#e8bd81','#ffebad')
fill(3,'#414762','#677b98','#a6bdcb','#e9f4ff')
tile(1)
for x,y,r in [(15,17,8),(9,20,6),(21,20,7),(15,22,5),(4,25,2),(28,26,2)]:
    d.ellipse((x-r,y-r,x+r,y+r), '#6c352b', INK)
    d.ellipse((x-r+1,y-r+1,x+r-2,y+r-3), '#ae5835')
    d.line((x-r+2,y-1,x,y-r+2),'#f6ae58',2)
d.polygon([(15,11),(10,9),(8,5),(13,5),(16,9),(19,5),(25,4),(23,9),(17,12)], '#316039')
d.line([(16,10),(20,7),(23,6)],'#b5df48',2)
finish(1)

tile(4)
d.polygon([(3,3),(9,4),(12,7),(20,7),(24,3),(29,5),(26,12),(24,16),(29,26),(25,29),(20,25),(16,28),(10,25),(5,28),(2,25),(7,15)],INK)
d.polygon([(5,5),(9,6),(12,9),(20,9),(25,5),(27,6),(22,16),(27,25),(25,27),(20,22),(16,26),(10,22),(5,26),(4,25),(9,15)],'#b86e47')
d.polygon([(7,6),(13,9),(20,9),(24,7),(20,14),(22,19),(18,18),(16,23),(13,18),(9,20),(11,13)],'#f6dbad')
for x,y in [(12,12),(16,13),(18,10),(15,17)]: d.line((x,y,x+1,y+2),'#c99d7a')
finish(4)

for i,trim,coat in [(5,'#94ddff','#f6fbff'),(6,'#ff9fc5','#ff8aa4'),(7,'#fdd272','#cf8954')]:
    tile(i)
    d.ellipse((12,1,19,8),INK); d.ellipse((14,3,17,6),'#f4b456')
    d.rounded_rectangle((3,5,28,29),radius=5,fill=INK)
    d.rounded_rectangle((5,7,26,26),radius=4,fill='#4e3841')
    for x in range(6,27,5): d.line((x,10,x,25),'#926143',2)
    if i == 5:
        for x in (10,18):
            d.rounded_rectangle((x,8,x+3,17),2,coat); d.line((x+2,10,x+2,15),'#f99ba2')
    if i == 7:
        for x,s in [(12,-1),(19,1)]:
            d.line([(x,15),(x+s*2,12),(x+s*3,8)],trim,2)
            d.line([(x+s*2,12),(x+s*5,10)],trim,2)
    d.ellipse((7,12,24,27),INK); d.ellipse((8,13,23,26),coat)
    d.ellipse((12,19,19,25),'#ffedcd')
    for x in (11,19):
        d.rectangle((x,17,x+1,19),INK); d.point((x,17),'white')
    d.polygon([(13,20),(18,20),(15,22)],'#ffc543' if i == 6 else '#503439')
    for y in (6,25):
        d.rectangle((3,y,28,y+3), '#be7342',INK); d.line((4,y+1,27,y+1),trim)
    for x in (4,26): d.rectangle((x,10,x+1,24), '#edaf5a')
    finish(i)

chart.resize((768,96),Image.Resampling.NEAREST).save(Path(__file__).resolve().parents[1]/'assets'/'reclamation.png')
