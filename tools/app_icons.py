from pathlib import Path
from PIL import Image
root = Path(__file__).resolve().parents[1]
a = root / 'assets/icon'
res = root / 'android/res'
im = Image.open(a/'island.png').convert('RGBA')
def scaled(n):
    return im.resize((n,n),Image.Resampling.NEAREST if n%64==0 else Image.Resampling.LANCZOS)
sizes = [16,20,24,32,40,48,64,96,128,256]
icons = [scaled(s) for s in sizes]
icons[-1].save(a/'tide.ico',sizes=[i.size for i in icons],append_images=icons[:-1])
for n in [16,32,64]:
    (a/f'{n}.rgba').write_bytes(scaled(n).tobytes())
for density,n in zip(['mdpi','hdpi','xhdpi','xxhdpi','xxxhdpi'],[48,72,96,144,192]):
    folder = res/('mipmap-'+density)
    folder.mkdir(exist_ok=True)
    scaled(n).save(folder/'island.png')
folder=res/'drawable-nodpi'
folder.mkdir(exist_ok=True)
canvas=Image.new('RGBA',(432,432))
canvas.alpha_composite(scaled(256),(88,88))
canvas.save(folder/'island_fg.png')
