"""季节遗迹装饰：每格 32px，列为变体，行依次为侧墙、下沿、地砖。"""
from pathlib import Path
from random import Random
from PIL import Image, ImageDraw

atlas = Image.new('RGBA', (128,192))
for garden in range(2):
    for row in range(3):
        for variant in range(4):
            rng = Random(82000+garden*100+10*row+variant)
            rand = rng.randint
            tile = Image.new('RGBA',(32,32)); d = ImageDraw.Draw(tile)
            def line(points,c,w=1): d.line(points,'#'+c,w)
            def rect(x,y,w,h,c): d.rectangle((x,y,x+w-1,y+h-1),'#'+c)
            def poly(points,c): d.polygon(points,'#'+c)
            def flower(x,y,red):
                if red:
                    poly([(x-3,y),(x-1,y),(x-1,y-3),(x+1,y-1),(x+3,y-2),(x+2,y+1),(x,y+2)],'b53846')
                    line([(x-2,y),(x,y+1),(x,y-2)],'ff8752');rect(x+1,y,2,1,'ea5537')
                else:
                    for dx,dy in [(0,-2),(-2,-1),(1,-1),(-1,1),(1,1)]:
                        rect(x+dx,y+dy,2,2,'d65d85');rect(x+dx,y+dy,2,1,'ffb4c6')
                    rect(x,y,1,1,'ffda82')
            def ice(x,y,dx,h,w):
                tip=(x+dx,y+h);mid=(x+dx//2,y+h//2)
                l=(mid[0]-w,mid[1]);r=(mid[0]+w,mid[1]);base=(x,y)
                poly([base,l,tip,r],'355aaa');poly([base,l,tip,mid],'53bce3');poly([tip,mid,r],'8eeaff');line([l,tip],'d2fcff');line([base,mid],'4879bd')
            if row==0:
                if garden:
                    line([(29,24),(20,17),(11,15),(4,7)],'32182a',4)
                    line([(29,23),(20,16),(11,14),(4,6)],'a55248')
                    line([(20,17),(15,8),(17,4)],'6b3440',2)
                    for _ in range(21):
                        x=rand(4,23);y=rand(4,11)+x//4
                        rect(x-2,y,5,3,'7f324f');flower(x,y,variant%2)
                    for x,y in [(23,20),(18,16),(8,11)]:flower(x,y,variant%2)
                else:
                    for x in range(4,30,4):rect(x,20+rand(-2,1),5,5,'385282')
                    for x in range(8,28,5):ice(x,23,rand(-7,2),-rand(9,21),rand(3,5))
                    for x in range(6,29,3):rect(x,rand(20,22),4,2,'91c6ed')
            elif row==1:
                if garden:
                    for x in range(2,28,6):
                        y=rand(10,21);line([(x,4),(x,y),(x+2,y+3)],'663149',2)
                        for j in range(9,y,4):rect(x+rand(-2,1),j,3,2,'af5262')
                    if variant!=1:
                        x=rand(9,19);y=rand(13,17)
                        line([(x,5),(x,y+11)],'d78556');rect(x-3,y-1,7,9,'592239');rect(x-4,y,9,6,'c03a37');rect(x-3,y,7,6,'ff7948');rect(x-2,y,4,6,'ffcb71');rect(x-2,y+1,2,4,'fff5b1');rect(x-2,y+7,5,1,'ec9356');rect(x-1,y+10,3,3,'bb4141')
                    for x in range(3,28,6):flower(x,rand(5,8),variant%2)
                else:
                    for x in range(3,28,4):ice(x,5,rand(-3,3),rand(8,25),rand(2,4))
                    for x in range(0,28,3):rect(x,4,3,rand(2,5),'93c7ec');rect(x,3,3,2,'dafaff')
            elif garden:
                for _ in range(rand(4,9)):
                    x,y=rand(5,23),rand(5,23);rect(x,y+1,3,1,'511e3380');rect(x,y,2,1,'ffc0c69f');rect(x+2,y-1,1,1,'ff839db0')
                if variant%2:flower(14,13,True)
            else:
                for _ in range(12):
                    x,y=rand(4,20),rand(7,18);rect(x,y,rand(2,6),2,'98d5ff32');rect(x,y,2,1,'deffff6a')
                line([(3,22),(10,16),(14,16),(20,10),(25,9)],'91ebff6b');line([(14,16),(18,18),(21,18)],'81d6ff58')
            atlas.paste(tile,(variant*32,(garden*3+row)*32))
atlas.save(Path(__file__).resolve().parents[1]/'assets/season_trim.png')
