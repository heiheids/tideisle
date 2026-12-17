"""先运行 cargo test --locked export_survey -- --ignored。仅排版 Rust 实测结果，所有岛固定倍率。"""
from pathlib import Path
import json
from PIL import Image, ImageDraw, ImageFont

folder = Path(__file__).resolve().parents[1] / 'target'
data = json.loads((folder / 'survey.json').read_text(encoding='utf8'))
base = min(a for _, _, a in data)
peak = max(a for _, _, a in data)
canvas = Image.new('RGB', (1680, 1220), '#082234')
draw = ImageDraw.Draw(canvas)

def label(x, y, s, size, color='#f6f0d8', bold=False, anchor='lm'):
    font = ImageFont.truetype('msyhbd.ttc' if bold else 'msyh.ttc', size)
    draw.text((x, y), s, fill=color, font=font, anchor=anchor)

label(40, 47, '群岛测绘    /    24 座离岸岛屿', 34, bold=True)
label(40, 92, '世界种子 73   ·   同一比例尺   ·   依实测面积由小到大排列，非地理位置', 20, '#9abecf')
label(1640, 47, f'最大 / 最小    {peak / base:.2f} ×', 30, '#fcd488', True, 'rm')
label(1640, 92, '面积采样：4 × 4 世界单位    /    浅蓝为浅海，不计入陆地', 18, '#9abecf', anchor='rm')
for j, (idx, name, area) in enumerate(sorted(data, key=lambda e:e[2])):
    x, y = 40 + 268 * (j % 6), 135 + 264 * (j // 6)
    draw.rounded_rectangle([x, y, x+256, y+252], 10, '#0f3046')
    tile = Image.open(folder / f'survey-{idx}.png').resize((200, 200), Image.Resampling.LANCZOS)
    canvas.paste(tile, (x+28, y+5))
    label(x+12, y+22, f'{idx + 1:02}', 15, '#6c99ad')
    label(x+13, y+225, name, 19, bold=True)
    label(x+242, y+225, f'{area / base:.2f} ×', 20, '#a0e5d8', True, 'rm')
    if j == 0:
        draw.line((x+14, y+183, x+64, y+183), '#ffffff', 2)
        label(x+39, y+170, '400', 14, anchor='mm')
canvas.save(folder / 'coast-survey.png')
