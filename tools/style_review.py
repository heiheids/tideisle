"""离线画风对照。先在 target/preview181 运行五组预览，报告直接嵌入原始 PNG。"""
from pathlib import Path
import base64
root=Path(__file__).resolve().parents[1]
source=root/'target/preview181'
out=root/'潮生岛-v0.18.1-画风对照报告.html'
pages=[]
def pair(tag,title,summary,examples,action,files):
    pages.append((tag,title,summary,examples,action,files))

pair('保留','海岸、树木与起始岛','老图和新图的主角都能一眼找到。沙滩、浅海、深海的明暗顺序，树冠朝左上受光的方向和角色深色描边都延续了下来。新版留白更大，中央的小湖也让出生点更容易记住。',[('old/island','工程留存 · 起始岛与树冠'),('island','当前 · 潮滩、淡水湖与资源')],'保留现有海水和植被。树木减少是资源分布的改动，不建议为了接近旧画面重新堆满资源。','terrain.rs / render/canopy.rs')
pair('先改','工业设备与地面接触','旧木屋、村屋能看见屋顶、墙面和底部阴影。发电机和储存机的大部分面积由同宽深边框、内框、正面图标组成，尤其在连排时像一组放在地上的物品格。道路和线缆又几乎一样平，远看很难区分设备的厚度。',[('village','村庄 · 屋顶高光、墙面、落地阴影'),('industry-line','生产线 · 看右上角设备与两侧箱体')],'先试做发电机和集装箱。把正面符号缩成铭牌，顶部加一条亮边，前壁压暗，右下留短接地阴影。保留传送带箭头、线缆连接点和 80×80 的占地。','industry/paint.rs / industry/paint/chassis.rs')
pair('先改','战斗预警与头顶信息','地表野兽的名字基本贴着各自的轮廓。狭窄地牢内，首领血条、黄色招式圆环、红色命中区、角色描边与提示框挤在同一片区域。多人靠近时，最需要看清的脚底和躲避方向容易被挡住。',[('beasts','地表 · 野兽轮廓与等级标签'),('grove-pulse','泥土洞穴 · 首领近身与多层技能提示'),('pair-charge','双敌蓄力 · 红色落点与人物重合'),('snow-pulse','石头洞穴 · 技能圈叠在人物脚下')],'优先保留危险边界、脚底与首领血条。普通怪远距离只显示等级，受击或悬停再展开名称。招式装饰移到预警边缘。对照时观察两只敌人夹击下能否看清安全出口。','wild/plates.rs / wild/pulse.rs / ruins/')
pair('局部修','石壁、泥层与熔岩池','地表的轮廓和色块变化比较自然。地下石壁的晶簇、泥层的根须有辨识度，岩浆池也能快速判断禁行范围。偏差集中在长直边，同一段亮线沿整格拐直角，熔岩表面的小短线间距接近。',[('cave-rock','石厅 · 碎岩与晶簇'),('cave-clay','泥洞 · 横向土层与根须'),('volcano','地表 · 火山岛和岸线'),('cave-lava','熔池 · 细亮边与规则转角')],'沿边增加两三种焦岩缺口和暗色碎块，让亮边有粗细变化。装饰只落在不可走区域，避免误导碰撞判断。保留高对比的危险色。','ruins/cavern.rs / dungeon/caves.rs')
pair('局部修','工具、矿石与装备图标','前两排旧工具有渐变金属和木柄绑线。第三排的锄头、割胶刀和刀片使用较大的纯色色块，第四排后半的工业图标正面感更强。小尺寸下动作容易辨认，放大后层次差别更明显。新矿物亮部更强，稀有矿辨识度也更高。',[('equipment','同一画布 · 旧材料与工具、后期工具和设备'),('tools16','手持对照 · 两种镰刀和四把锄头'),('old/ore','工程留存 · 早期矿点'),('outcrops','当前 · 多种矿物同屏')],'先给工业图标增加一档中间色和局部反光。镰刀方向、锄头薄刃、稀有矿高亮都保留。以快捷栏实物尺寸判断，放大图只用来定位边缘。','tools/industry_icons.py / tools/orchard_icons.py / render/outcrops.rs')
pair('保留','八种作物和四格种植盘','左五列是原有作物，右三列是本次新增。植株共用 24×24 逻辑网格、低矮土堆与三段生长节奏。番茄靠红色果串辨认，西瓜用深浅条纹，南瓜用橙色分瓣。种袋与食材有不同轮廓。自动化农田以窄金属边区分普通地块。',[('crops','同尺度对照 · 幼苗、成长期、成熟期、收成与种袋'),('industry-grow','普通地块与种植盘 · 看下方两排')],'保留种植盘内部土壤和四个种植位。两种瓜在幼苗期仍然相近，若需要远距离辨种，优先给南瓜加一片宽叶。不要在盘内增加机械装饰。','tools/crops.py / farm/produce.rs / industry/tray.rs')
pair('局部修','背包、制作与机器面板','旧版深青底、奶油色操作条、金色标题仍贯穿新版。新增背包筛选和排序占用了边角，配方材料在窄行里变小。厨房按原料和进度分栏，发电机右侧留白偏多，油量和燃料读数离槽位较远。',[('old/pack','工程留存 · 背包与合成'),('bag15','当前 · 筛选、排序和物品栏'),('kitchen','当前 · 烹饪队列'),('industry-gen','当前 · 燃油发电机')],'保留界面主色和圆角。将状态数值靠近对应槽位，统一标题与正文的字号层级。用小档复查配方文字，优先减字，再考虑缩小字体。','inventory.rs / industry/panel.rs / ui.rs')
pair('局部修','地图与标记','旧地图使用深蓝底和零散岛屿符号。新图增加了海域色斑、迷雾、旗标和右侧说明，内容更丰富。图例折叠后节省了空间，但亮色旗帜落在浅色水域时，轮廓不够突出。',[('old/map','工程留存 · 群岛海图'),('chart15','当前 · 全图与自定义标记')],'保留各海域颜色分区。把地形底色压低一档饱和度，给玩家、任务和自定义旗帜加统一暗边，先测试四个标记重叠的场景。','maps.rs / maps/pins.rs')
pair('保留','夜色与暖光','旧营地以橙色火光提亮角色，外圈的岸线和树冠仍可辨识。新版村庄使用暖窗和局部照明，工业区也保留了区域暖光。时间、天气和光源数量不同，截图仅能比较配色关系。',[('old/night','工程留存 · 篝火与夜色'),('night-town','当前 · 夜间村庄')],'保持近暖远冷。机器状态灯只需显示运行状态，避免扩大到与路灯相同的光圈。','lighting.rs / render.rs / village/layout.rs')
pair('保留','三档界面缩放','三张图使用相同的 1280×720 场景。切换时，农田与角色位置固定，快捷栏、状态栏和顶部按钮同步变化。下排是设置面板。大档能容纳完整面板，小档给场景留出更多空间。',[('hud-0','小 · 76%'),('hud-1','中 · 88%'),('hud-2','大 · 100%'),('scale-0','小 · 设置'),('scale-1','中 · 设置'),('scale-2','大 · 设置')],'桌面默认中档，手机默认大档。触控端仍建议在真机上复查小档的点击舒适度和长文本。','viewport.rs / panels.rs / main.rs')
pair('保留','封面、角色与村民','封面海面和树冠明暗过渡密集，角色选择页切换成大颗粒像素。场景用途不同，金色标题、青色边框和暖色木屋仍把两者联系起来。村民与玩家的头身比例、发色层次和脚底投影也接近。',[('title','当前首页 · 插画与菜单'),('characters','角色选择 · 人物像素与卡片')],'保留封面作为主视觉。后续新增角色沿用现有四向握点、头身比例和深色外轮廓。','title.rs / render/pose.rs / village/layout.rs')
pair('局部修','远洋树木、冰面与异色群系','森林能延续出生岛的树冠层次，冰裂纹和蛇岛的暗紫底色也能帮助辨认群系。相比之下，果树根部的放射状粗线占树高比例偏大，苹果像同尺寸红球直接贴在树冠上。冰面中间的裂纹与可通行边缘颜色也比较接近。',[('forest','森林 · 树冠颜色与暗部'),('apple','果树 · 苹果、树根与雪地交界'),('iceberg','冰面 · 裂纹和岸线'),('snakes','蛇岛 · 异色地面和树根')],'优先收窄果树根部线条，给果实分两档大小，加一点叶片遮挡和落地影。保留冰蓝和暗紫色调，让冰裂纹比实际边缘浅一档。','orchard.rs / render/canopy.rs / terrain.rs')
pair('保留','钓鱼、动物与村庄活动','细鱼线、红色浮标和低矮的动物投影不会盖住场景。地表白天的动物与村庄里的小人都保持了主角附近的像素密度。钓鱼进度沿用生存条配色，村庄活动则在角色头顶附近给出短提示。',[('cast','抛竿与浮标'),('fish','收线与钓鱼进度'),('day-fauna','动物和岛上资源'),('rite','村庄与活动提示')],'保留独立的玩法配色。扩大鱼种与动物库时，用尾鳍、耳朵和体型区分轮廓，避免只换颜色。','fishing.rs / wild.rs / village/customs.rs')
header="""<!doctype html><html lang=zh-CN><meta charset=utf-8><meta name=viewport content="width=device-width,initial-scale=1"><title>潮生岛 · 画风对照与调整建议</title>
<style>
*{box-sizing:border-box}body{margin:0;background:#f6f4ee;color:#123343;font:16px/1.78 "Microsoft YaHei",sans-serif}main,header>div{width:min(1200px,92%);margin:auto}header{background:#0e323f;color:#f3f6ee;border-top:7px solid #eeb64a;padding:38px 0}header p{font-size:18px;max-width:920px;color:#d6ebe4}header small{color:#f5ce74;letter-spacing:3px}h1{font-size:clamp(28px,4vw,46px);line-height:1.25;margin:14px 0 18px}h2{font-size:24px;line-height:1.5;margin:0 0 12px}p{margin:10px 0 17px}nav{display:flex;gap:9px;flex-wrap:wrap;margin:22px 0 16px}button,a{font:inherit;color:inherit;cursor:pointer}button{border:1px solid #bfd4cb;border-radius:6px;background:#fff;padding:6px 16px}button.on{color:white;background:#15565e;border-color:#15565e}article{padding:30px 0 29px;border-top:1px solid #bfd1cb;break-inside:avoid}article p{max-width:1000px}span{font-weight:700;color:#24564a;font-size:14px;background:#d2eadb;padding:5px 11px;border-radius:4px;vertical-align:middle;white-space:nowrap}article[data-t=先改] span{background:#f8d4c7;color:#892d1c}article[data-t=局部修] span{color:#815015;background:#ffe4a6}.grid{display:grid;grid-template-columns:repeat(2,1fr);gap:16px}.three{grid-template-columns:repeat(3,1fr)}figure{margin:0;background:#113643;color:white;border-radius:8px;overflow:hidden}figure button{padding:0;border:0;display:block;background:#113643;width:100%;cursor:zoom-in}img{display:block;width:100%;height:auto}figcaption{padding:9px 16px;font-size:14px;color:#d4e8e5}aside{border-left:4px solid #238479;padding:10px 16px;margin:17px 0 6px;background:#e6efe8}code,footer,.note{font-size:14px;color:#476469;overflow-wrap:anywhere}footer{padding:25px 0 55px;border-top:1px solid #b7ccc8}dialog{border:0;color:white;background:#122d39;max-width:96vw;border-radius:10px;padding:10px}dialog img{max-width:92vw;max-height:82vh;object-fit:contain;width:auto;margin:auto}dialog::backdrop{background:#081f2ee6}dialog button{background:transparent;color:white;padding:2px 14px;float:right}dialog p{margin:8px}.key{opacity:.52;font-size:17px;padding-right:10px}summary{cursor:pointer;font-weight:bold}details{margin:0 0 24px;padding:14px 20px;border:1px solid #bfd1cb;border-radius:6px;background:#fffcf5}details b{color:#117569}a{color:#155c65}
@media(max-width:720px){.grid,.three{grid-template-columns:1fr}h2{font-size:21px}header{padding:20px 0}button{padding:5px 9px}}@media print{header{color:#163848;background:white;padding:10px}header p,header small{color:#143949}nav,dialog{display:none}article{display:block!important}body{font-size:12px}figcaption{color:black}}
</style>
<header><div><small>潮生岛　/　TIDE ISLE　 ·　 0.18.1</small>
<h1>哪些画面值得统一？</h1><p>建议先改两处。给工业设备补出体积，让战斗预警避开人物。海岸、村庄和农作物已经能放在同一幅画面里，整套重画的收益有限。</p></div></header><main>
<nav>FILTER</nav>
<details open><summary>建议先用两张样图决定是否继续</summary><p><b>第一张</b>　把一台发电机和一只集装箱放在木屋、种植盘旁。保持视角与格子尺寸，比较改前改后的接地感，同时确认进出料箭头依然清晰。</p>
<p><b>第二张</b>　保留同一帧双敌夹击，减少普通怪标签和特效中心亮度。检查能否一眼找到角色脚底、预警边界与可走方向。</p></details>
<p class=note>点击任意图片看原图，按 Esc 关闭。标有“工程留存”的是工程根目录旧截图，其余为当前 Windows 版实机预览或同尺度图集。旧截图没有完整版本记录，场景布置、昼夜和 UI 尺寸也有差异。建议按轮廓、光源、颜色与信息遮挡判断。下列优先级属于美术评审建议，未批量替换现有素材。</p>"""
def picture(src,caption):
    path=(root/src[4:] if src.startswith('old/') else source/src).with_suffix('.png')
    data=base64.b64encode(path.read_bytes()).decode('ascii')
    return f'<figure><button aria-label="{caption}"><img loading="lazy" alt="{caption}" src="data:image/png;base64,{data}"></button><figcaption>{caption}</figcaption></figure>'
filters=''.join(f'<button data-id="{t}" class="{"on" if t=="全部" else ""}">{t}　{sum(t=="全部" or t==p[0] for p in pages)}</button>' for t in ('全部','先改','局部修','保留'))
with out.open('w',encoding='utf8') as f:
    f.write(header.replace("FILTER",filters))
    for i,(tag,name,description,figs,advice,code) in enumerate(pages,1):
        f.write(f'<article data-t="{tag}"><h2><b class=key>{i:02}</b>{name}　<span>{tag}</span></h2><p>{description}</p><div class="grid {"three" if len(figs)==6 else ""}">')
        for img in figs: f.write(picture(*img))
        f.write(f'</div><aside><b>建议　</b>{advice}</aside><code>相关文件　{code}</code></article>')
    f.write("""<footer>潮生岛 · 0.18.1　　评审范围为代表性场景和常用交互，静帧无法评估完整动画节奏或真机触控体验。<a href="#">回到顶部 ↑</a></footer>
</main><dialog><img alt="大图"><p><button>关闭</button><b></b></p></dialog>
<script>
const dlg=document.querySelector('dialog');
document.querySelectorAll('figure button').forEach(b=>b.onclick=()=>{const im=b.firstElementChild;dlg.querySelector('img').src=im.src;dlg.querySelector('b').textContent=im.alt;dlg.showModal()});
dlg.onclick=()=>dlg.close();
document.querySelectorAll('nav button').forEach(b=>b.onclick=()=>{document.querySelector('.on').classList.remove('on'); b.classList.add('on');document.querySelectorAll('article').forEach(a=>a.hidden=b.dataset.id!=='全部'&&a.dataset.t!==b.dataset.id)});
</script></html>""")
print(len(pages),sum(len(p[3]) for p in pages),out.stat().st_size)
