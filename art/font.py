"""离线生成字体子集。用法：python art/font.py 你的NotoSansSC可变字体.ttf"""
from pathlib import Path
import sys
from fontTools import subset
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont
root = Path(__file__).resolve().parents[1]
chars = set(''.join(p.read_text(encoding='utf8') for p in (root/'src').glob('*.rs')))
chars |= {chr(n) for n in range(32,127)}
font = TTFont(sys.argv[1])
chars -= set('\n\t\r')
missing = chars - set(map(chr, font.getBestCmap()))
if missing:
    print('缺少字符:', missing)
s = subset.Subsetter()
# 保留完整字库，不能只收录源码里的字：玩家姓名在运行时确定。
s.populate(unicodes=list(font.getBestCmap()))
s.subset(font)
instantiateVariableFont(font, {'wght':550}, inplace=True)
font.save(root/'assets'/'chinese.ttf')
