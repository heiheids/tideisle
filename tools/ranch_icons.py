"""生成 v0.18.32 四项物品的图标，并拼到已有工业图集之后。
运行：python tools/ranch_icons.py
保持旧图集 62 格逐像素不变，仅填末尾空格并新增一行。
"""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter

assets = Path(__file__).resolve().parents[1] / 'assets'
ink = '#191a31'
sheet = Image.open(assets / 'industry.png').convert('RGBA')
assert sheet.size in ((1536, 384), (1536, 480))
new = Image.new('RGBA', (1536, 480), (0, 0, 0, 0))
new.paste(sheet.crop((0,0,1536,288)))
new.paste(sheet.crop((0,288,1344,384)), (0,288))
icons = {}

def art(name, paint):
    im = Image.new('RGBA', (48, 48))
    paint(ImageDraw.Draw(im), im)
    out = Image.new('RGBA', im.size, ink)
    out.putalpha(im.getchannel('A').filter(ImageFilter.MaxFilter(3)))
    out.alpha_composite(im)
    icons[name] = out.resize((96, 96), Image.Resampling.NEAREST)

# 拴绳：暖棕编织绳圈，铜色扣环和红布握把。
def leash(d, _):
    d.ellipse((7, 6, 42, 38), outline=ink, width=9)
    d.ellipse((10, 9, 39, 35), outline='#9d4f2d', width=5)
    d.ellipse((13, 12, 36, 32), outline='#f1b25a', width=2)
    # 绳结和牵引段
    for x, y, w in [(11, 15, 4), (15, 9, 4), (22, 7, 4), (29, 9, 4), (34, 14, 4)]:
        d.rectangle((x, y, x + w, y + 3), fill='#ffe0a0')
    d.line((35, 31, 40, 39), fill=ink, width=8)
    d.line((35, 31, 40, 39), fill='#db9756', width=4)
    # 握把及金属扣
    d.rounded_rectangle((31, 32, 43, 40), radius=3, fill=ink)
    d.rounded_rectangle((33, 33, 41, 38), radius=2, fill='#e65c43')
    d.rectangle((35, 34, 39, 35), fill='#ffc28d')
    d.ellipse((6, 34, 15, 42), fill=ink)
    d.ellipse((8, 35, 13, 40), fill='#ffc85a')
    d.ellipse((10, 37, 12, 39), fill=ink)

# 畜牧围栏：蜜色木栏、圆头立柱和青绿色牧场标记。
def ranch(d, _):
    shade, wood, hi, edge = '#763c2c', '#c67841', '#f6c171', '#321f29'
    # 两根圆头立柱
    for x in (9, 32):
        d.rounded_rectangle((x - 1, 7, x + 8, 42), radius=4, fill=edge)
        d.rectangle((x, 10, x + 6, 40), fill=shade)
        d.rectangle((x + 1, 11, x + 4, 39), fill=wood)
        d.rectangle((x + 1, 12, x + 2, 31), fill=hi)
        d.ellipse((x, 7, x + 6, 13), fill=hi)
    # 栏板与斜撑
    for y in (17, 28):
        d.rounded_rectangle((4, y - 1, 44, y + 8), radius=3, fill=edge)
        d.rectangle((5, y, 43, y + 6), fill=wood)
        d.rectangle((6, y, 42, y + 1), fill=hi)
        d.line((10, y + 6, 34, y + 2), fill=shade, width=2)
    for x, y in [(12, 20), (18, 20), (24, 20), (30, 20), (12, 31), (18, 31), (24, 31), (30, 31), (36, 31)]:
        d.point((x, y), fill=edge)
    # 中间的牧场标牌
    d.ellipse((16, 18, 32, 34), fill=edge)
    d.ellipse((18, 20, 30, 32), fill='#37bda3')
    d.polygon([(21, 29), (21, 23), (24, 27), (27, 23), (27, 29)], fill='#d6fff0')
    d.line((20, 23, 22, 21), fill='#9effe3', width=1)

# 黏土矿：灰蓝碎石托着橙棕陶土矿脉，高光清楚区别于普通石块。
def clay(d, _):
    outline, deep = '#2f2637', '#6e4b57'
    rock, mid, light = '#b8998f', '#dcb6a1', '#fff0d5'
    clay_dark, clay, gold = '#9e4829', '#de713b', '#ffc069'
    d.polygon([(6, 28), (11, 13), (23, 5), (34, 8), (42, 18), (44, 31), (34, 42), (16, 43), (8, 37)], fill=outline)
    d.polygon([(8, 27), (13, 15), (23, 8), (33, 10), (40, 19), (41, 30), (32, 39), (17, 40), (10, 35)], fill=rock)
    d.polygon([(10, 27), (14, 16), (23, 9), (32, 11), (31, 18), (23, 15), (17, 21), (15, 31)], fill=mid)
    d.line((14, 15, 24, 9, 33, 12), fill=light, width=2)
    # 不规则陶土矿脉
    for pts, col in [([(13, 29), (20, 23), (25, 26), (33, 17), (38, 22), (34, 29), (27, 32), (23, 39), (18, 36)], clay_dark),
                     ([(16, 30), (21, 26), (25, 29), (32, 20), (35, 23), (30, 30), (25, 34), (21, 37), (19, 34)], clay),
                     ([(22, 17), (27, 16), (29, 19), (25, 23), (21, 21)], clay),
                     ([(33, 31), (37, 27), (39, 30), (36, 35), (33, 35)], clay_dark),
                     ([(34, 32), (36, 29), (37, 31), (35, 33)], clay)]:
        d.polygon(pts, fill=col)
    d.line((20, 25, 23, 21, 27, 18), fill=gold, width=2)
    d.line((29, 25, 33, 20), fill=gold, width=1)
    d.line((22, 33, 24, 31), fill=gold, width=1)
    d.rectangle((12, 31, 14, 32), fill=mid)
    d.rectangle((30, 37, 34, 38), fill=deep)

# 耙子：斜置木柄配铜色横齿，和锄头、铲子轮廓明显不同。
def rake(d, _):
    edge, shade, wood, highlight = '#30212a', '#7c432c', '#ca823f', '#ffd283'
    steel, glint = '#358895', '#8df2e6'
    # 木柄
    for off, col in [(0, edge), (1, shade), (2, wood), (3, highlight)]:
        d.line((6 + off, 43 + off // 2, 32 + off, 8 + off // 2), fill=col, width=4)
    d.ellipse((3, 38, 11, 45), fill=edge)
    d.ellipse((5, 39, 9, 43), fill=wood)
    # 横向耙头
    d.line((22, 9, 43, 24), fill=edge, width=7)
    d.line((23, 10, 41, 23), fill=shade, width=4)
    d.line((24, 10, 40, 21), fill=steel, width=2)
    d.line((25, 10, 32, 15), fill=glint, width=1)
    # 六个向下的耙齿，错落排列形成弧度
    for i, (x, y) in enumerate([(22, 10), (26, 13), (30, 16), (34, 18), (38, 21), (43, 24)]):
        length = 13 - abs(i - 2)
        d.line((x, y, x - length + 2, y + length + 2), fill=edge, width=5)
        d.line((x, y, x - length + 3, y + length), fill=steel, width=2)
        d.point((x, y), fill=glint)
    # 绑绳
    d.line((28, 12, 32, 10), fill='#e65c43', width=2)
    d.line((29, 13, 33, 11), fill='#ffb69b', width=1)

art('leash', leash)
art('ranch', ranch)
art('clay', clay)
art('rake', rake)
for i, name in enumerate(['leash', 'ranch', 'clay', 'rake']):
    cell = 62 + i
    new.alpha_composite(icons[name], (cell % 16 * 96, cell // 16 * 96))
new.save(assets / 'industry.png', optimize=True)
print('新增图标:', ', '.join(icons), '图集尺寸:', new.size)
