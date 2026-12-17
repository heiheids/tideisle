"""按整张蓝图烘焙石材；游戏按格裁切，砖缝无需与碰撞网格重合。"""
from pathlib import Path
from random import Random
from PIL import Image, ImageDraw

SIDE = 35 * 28
PALETTE = [(128, 91, 64), (39, 82, 74), (91, 54, 53), (50, 77, 99)]


def pavement(zone, base):
    rng = Random(48731 + zone)
    pick = rng.randint
    def tint(delta):
        return tuple(max(0, c + delta) for c in base)
    im = Image.new('RGB', (SIDE, SIDE), tint(-24))
    d = ImageDraw.Draw(im)
    y = -8
    while y < SIDE:
        h = pick(14, 25)
        x = -pick(3, 42)
        while x < SIDE:
            w = pick(22, 52)
            value = pick(-7, 8)
            a, b = x + w - 2, y + h - 2
            # 崩角、上沿反光与背光面，避免每块砖都有等宽黑框。
            cut = pick(1, 4)
            d.polygon([(x+cut,y),(a-1,y),(a,y+1),(a,b-2),(a-2,b),(x+1,b),(x,b-1),(x,y+cut)],tint(value))
            d.line([(x,y+cut+3),(x,y+cut),(x+cut,y),(a-pick(1,9),y)],tint(value+13))
            d.line([(a,b-4),(a-2,b),(x+4,b)],tint(value-12))
            for _ in range(w*h//25):
                px, py = pick(x+2,a-4),pick(y+2,b-2)
                d.line((px,py,px+pick(0,3),py), tint(value+pick(-10,8)))
            if pick(0,4)==0:
                p = [(x+pick(5,w-9),y)]
                for _ in range(pick(2,4)):
                    p.append((p[-1][0]+pick(-4,4),p[-1][1]+pick(1,3)))
                d.line([(u+1,v) for u,v in p], tint(value+9))
                d.line(p,tint(-26))
            if pick(0,3)==0:
                # 地表附着物聚集在接缝处，色差低于攻击和拾取标记。
                for _ in range(pick(4,12)):
                    u,v=x+pick(-6,9), y+pick(-3,4)
                    if zone==0:  # 风沙和细砂脊
                        d.line((u,v,u+pick(1,9),v-1),rng.choice([(155,111,71),(141,98,63)]))
                    elif zone==1:  # 潮湿苔藓
                        d.ellipse((u,v,u+pick(2,5),v+2),(45,91,62))
                        d.point((u+1,v),(77,112,67))
                    elif zone==2:  # 炉渣与冷却岩片
                        d.polygon([(u,v),(u+3,v-1),(u+2,v+1),(u,v+1)],(62,43,49))
                        d.point((u+1,v-1),(120,72,59))
                    else:  # 霜痕
                        d.line((u,v,u+3,v-2),(67,96,117))
                        d.point((u+3,v-2),(86,118,136))
            x += w
        y += h
    return im


if __name__ == '__main__':
    atlas = Image.new('RGB',(SIDE*2,SIDE*2))
    for i, base in enumerate(PALETTE):
        atlas.paste(pavement(i,base),(SIDE*(i%2),SIDE*(i//2)))
    atlas.save(Path(__file__).resolve().parents[1]/'assets'/'ruin_paving.png',optimize=True)
