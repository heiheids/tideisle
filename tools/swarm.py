"""运行 python -B tools/swarm.py；只生成地牢图集，预览写入 target。"""
from pathlib import Path
from PIL import Image
from swarm_art import Tile
from swarm_hive import worm, grub, beetle, queen
from swarm_grave import skeleton, zombie, wisp, king
from swarm_palace import jelly, crab, star, emperor

ROOT = Path(__file__).resolve().parents[1]
# 行号绑定 kind 13..24，前九行为普通单位，最后三行为首领。
ROWS = (worm, grub, beetle, skeleton, zombie, wisp, jelly, crab, star, queen, king, emperor)


def build():
    sheet = Image.new('RGBA', (384,768))
    frames = [Image.new('RGB',(320,216),'#293047') for _ in range(6)]
    unique = set()
    for i, draw in enumerate(ROWS):
        for f in range(6):
            tile=Tile(f)
            draw(tile)
            im=tile.done()
            l,t,r,b=im.getbbox()
            assert min(l,t,64-r,64-b)>=1, (draw.__name__, f, im.getbbox())
            assert set(im.getchannel('A').tobytes())=={0,255}
            unique.add(im.tobytes())
            sheet.paste(im,(f*64,i*64))
            row,col = divmod(i,3) if i<9 else (i-9,3)
            frames[f].paste(im,(8+80*col,4+72*row),im)
    assert len(unique)==72
    sheet.save(ROOT/'assets/swarm.png')
    target=ROOT/'target'
    target.mkdir(exist_ok=True)
    frames=[im.resize((960,648),Image.Resampling.NEAREST) for im in frames]
    frames[0].save(target/'swarm171.png')
    frames[0].save(target/'swarm171.gif',save_all=True,append_images=frames[1:],duration=140,loop=0,disposal=2)
    print('OK: 72 distinct padded RGBA tiles')


if __name__=='__main__':
    build()
