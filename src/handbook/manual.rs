//! 手册补充章节：把原先只存在于面板、物品提示或攻略文档里的规则收回岛民手册。
//! 每张卡片与物品索引共用编号；新增页面不改动旧页的索引或顺序。
use super::Tip;

pub(super) const CAMP: [[Tip; 4]; 3] = [
    [
        (
            53,
            "木屋 · 睡到清晨",
            "Cottage · Sleep until dawn",
            "靠近木屋右键并确认睡眠：全岛时间跳到下一个 06:00。作物长大、炉火继续烹饪，先捡起地上易消失的物品。",
            "RMB a nearby cottage and confirm: island time skips to 06:00. Crops grow and stoves keep cooking. Pick up loose loot first.",
        ),
        (
            53,
            "睡眠与复活点",
            "Sleep and respawn",
            "成功睡过的木屋会记作复活点。阵亡后在它旁边安全处重生；该木屋被拆或位置被堵时回到出生岛。",
            "The last cottage you slept in becomes your respawn. You wake beside it, or on the spawn island if it is gone or blocked.",
        ),
        (
            280,
            "全岛成就",
            "Island achievements",
            "菜单 → 成就与挑战列出 12 项全岛里程碑。达成后永久保留，拆掉建筑或换角色不会撤销。",
            "Menu → Achievements & Challenge tracks 12 shared milestones. Unlocks are permanent even if you rebuild or switch characters.",
        ),
        (
            222,
            "挑战模式",
            "Challenge mode",
            "仅生存或极限岛可开，新旧岛均由房主在菜单切换；休闲、创造不可开。怪物伤害 ×5、生命 ×3、击杀掉落 ×2，宝匣与温和动物不变。",
            "Only Survival or Hardcore islands can toggle Challenge, including old ones; the host decides. Foes deal ×5, have ×3 HP, drop ×2. Vaults and passive animals are unchanged.",
        ),
    ],
    [
        (
            52,
            "制作批次与工作台",
            "Batches and workbenches",
            "随身或工作台点标题切换 ×1 / ×10 / ×100 / 最大，Shift＋左键做 10 次；材料或空位不足时尽量做。工作台能用 32 小格内的箱子。",
            "Click the title to cycle ×1/×10/×100/Max; Shift+LMB crafts 10 times. Materials or space cap the batch. Benches use chests within 32 cells.",
        ),
        (
            60,
            "背包手势与销毁格",
            "Bag gestures and trash",
            "点拿整组，右键取半或放一件，Shift＋右键拖整组穿戴。销毁格只保留最近一组，右键可取回；拖入下一组才永久销毁。",
            "Click moves a stack; RMB takes half or places one; Shift+RMB drag equips or transfers. Trash keeps your last stack, RMB restores it; the next drop overwrites it.",
        ),
        (
            60,
            "整理、锁格与补货",
            "Sort, lock and restock",
            "箱内点「整理箱子」「锁定箱格」「存入同类」「一键补货」；锁格跳过整理与自动存取，快捷栏不参与存取。背包「整理」只排装备与符石。",
            "Chests offer Sort, Lock slots, Store alike and Restock. Locked slots stay put; hotbar items are excluded. Bag Sort only orders gear and runes.",
        ),
        (
            280,
            "创造模式与取样",
            "Creative and copying",
            "只有创造开局、或曾由创造切到生存的岛可由房主切换模式。创造背包是免费目录，建造免耗材；中键复制场景一件，Shift＋中键整组。",
            "Only Creative-origin islands can toggle back, including after switching to Survival. Creative crafting and building are free. MMB copies a scene item; Shift+MMB copies a stack.",
        ),
    ],
    [
        (
            4,
            "休闲模式 · 不主动受袭",
            "Relaxed · No aggression",
            "全岛共用的永久规则。生物不会主动攻击你，受击也只会逃跑；仍会消耗饱食与水分，探索、采集和建造照常。",
            "A permanent island rule. Creatures never attack and only flee when struck. Hunger and thirst still drain; exploration, gathering and building remain.",
        ),
        (
            222,
            "生存模式 · 标准挑战",
            "Survival · Standard",
            "探索群岛、采集建造、抵御野兽与首领。会饥饿口渴，阵亡会掉装备和物资并可回来拾取；适合第一次游玩。",
            "Explore, build and fight beasts and bosses. Hunger and thirst apply, and death drops gear and supplies you can recover. Best for a first game.",
        ),
        (
            280,
            "极限模式 · 全岛一条命",
            "Hardcore · One shared life",
            "全岛所有玩家共用一条命：任何一人死亡，整个存档立即封存，只能以灵魂观战，不能继续操作或复活。请谨慎选择。",
            "Everyone shares one life. Any player's death seals the whole save into read-only spectator mode. No revival or further control is possible. Choose carefully.",
        ),
        (
            52,
            "创造模式 · 自由建造",
            "Creative · Free building",
            "可自由飞行，右键点海图空白传送，背包取物和建造都免材料。只有创造开局的岛能由房主在背包旁切到生存或切回。",
            "Fly freely, right-click open chart to warp, and take or place items at no cost. Only Creative-origin islands may toggle between Creative and Survival.",
        ),
    ],
];

pub(super) const SURVIVAL: [[Tip; 4]; 1] = [[
    (
        4,
        "八种作物",
        "Eight crops",
        "小麦、大米、土豆、胡萝卜、玉米、番茄、西瓜、南瓜。采野草可找到种源；多数收获后留种，已翻耕地不必重锄。",
        "Wheat, rice, potatoes, carrots, corn, tomatoes, watermelon and pumpkin. Wild grass yields seeds; most harvests leave seed. Tilled soil stays.",
    ),
    (
        384,
        "锄头范围与退耕",
        "Hoes and restoring soil",
        "石、铜、铁、合金锄分别翻 1、3、5、9 格，遇阻略过。耙子只把无作物的已翻耕地恢复原貌，不退料，也不影响自动农田。",
        "Stone, copper, iron and alloy hoes till 1, 3, 5 and 9 cells, skipping obstacles. A rake restores empty tilled soil only; no refund, no effect on automated farms.",
    ),
    (
        76,
        "进食与料理增益",
        "Eating and dish buffs",
        "食物和料理提供速度、攻击、防御、渔运或采集等临时增益，同类只刷新不叠倍率。具体数值与时长点物品查看；进食有短暂冷却。",
        "Dishes grant temporary speed, power, defense, fishing luck or gathering buffs; repeats refresh, never multiply. See each item for values. Eating has a short cooldown.",
    ),
    (
        331,
        "冰与降温补水",
        "Ice and cooling",
        "食冰或清凉料理可让饮水消耗减半，只刷新、不叠加。有些料理还有额外稀有增益；暖心炖梨可解除冻缓。",
        "Ice and chilled dishes refresh a half-rate thirst drain; they do not stack. Some dishes add a rare extra buff. Stewed pear clears Chill.",
    ),
]];

pub(super) const VOYAGE: [[Tip; 4]; 1] = [[
    (
        26,
        "木筏 · 随身渡海",
        "Rafts · Carry to sail",
        "工作台用 4 木材和 1 绳子造木筏。随身带着即可从岸边下海，也可对海面放置后登筏；远航前备好食物、水和回程工具。",
        "Craft a raft with 4 wood and 1 rope. Carry it to set sail from shore, or place it on water and board. Pack food, water and a way home.",
    ),
    (
        280,
        "昼夜、季节与潮汐",
        "Daylight, seasons and tides",
        "一整天 240 秒，每季 5 天；半日潮约每分钟在高低潮间交替。左上角显示时间、天气和潮位：低潮更适合赶海拾贝。",
        "A full day lasts 240 s and a season 5 days. The half-day tide cycles roughly each minute. The top-left status shows time, weather and tide: low tide exposes more forage.",
    ),
    (
        77,
        "宝藏岛",
        "Treasure Island",
        "大约每 15 天有机会出现一次，停留约 10 分钟。它在已加载视野外悄悄出现，不自动标在海图上；看见奇异沙洲就留意贝壳与珍珠。",
        "May appear roughly every 15 days for about 10 minutes outside your current view. It is not marked automatically; explore odd shoals for shells and pearls.",
    ),
    (
        264,
        "照明与夜晚",
        "Light and night",
        "火把、路灯、水晶灯等照明能压低黑暗，范围内不会新刷敌对怪物，但赶不走已出现的敌人；出生岛不刷敌对怪物。",
        "Torches, lamps and crystal lights hold back the dark and stop hostile respawns in range, but do not repel enemies already there. Spawn island is safe.",
    ),
]];

pub(super) const BUILD: [[Tip; 4]; 1] = [[
    (
        52,
        "围栏、门与朝向",
        "Fences, gates and rotation",
            "普通栅栏、围墙和门会挡路，邻接围挡自动转角。电脑 Alt＋左键旋转围挡，门可开关；畜牧围栏不挡玩家，只约束温和动物。",
            "Ordinary fences, walls and gates block movement and join at corners. Alt+LMB rotates barriers; gates open and close. Ranch fences never block players.",
    ),
    (
        264,
        "灯具的放置与移动",
        "Placing and moving lights",
        "火把与悬浮灯直接放在地面上照明，不占建筑格、不挡路；悬浮灯可左键拖动。空手 Shift＋左键可回收。路灯、水晶灯等固定灯具按建筑规则放置。",
        "Torches and hover lanterns sit above the ground without blocking movement or using a building cell; hover lanterns can be dragged with LMB. Shift+LMB recovers small lights without a tool. Street and crystal lamps follow building rules.",
    ),
    (
        414,
        "电缆 · 底层叠放",
        "Cables · Stack underneath",
        "电缆铺在底层，不占格，也不挡建造、通行或交互，可与机器、建筑、道路和矿藏叠放。空手 Shift＋左键只取电缆，安卓空手开强化轻点。",
        "Cables lie underneath without using a cell or blocking building, walking or interaction. They stack with machines, buildings, roads and deposits. Empty-handed Shift+LMB takes only the cable.",
    ),
    (
        31,
        "回收设施带什么工具",
        "Tools for recovering structures",
        "先清空储物，靠近设施再回收。斧、镐、铲、锄或有等级的钓竿都算工具，并非只限镐；灯、电缆另有空手回收方式。",
        "Empty storage first, then recover a nearby structure. Any tiered tool works: axe, pick, shovel, hoe or fishing rod, not only a pick. Lights and cables have their own empty-hand methods.",
    ),
]];

pub(super) const INDUSTRY: [[Tip; 4]; 4] = [
    [
        (
            408,
            "采矿采石机",
            "Quarry drill",
            "放在矿脉 4 大格内，面板选矿种后通电、润滑即连续出矿。石块每批 6，煤 5～10，常见矿与粘土矿 3，稀有矿更慢；不消耗原矿点。",
            "Place within 4 large tiles of veins, pick the ore then power and lubricate it. Stone yields 6, coal 5–10, most ores and clay 3; rarer ores take longer. Nodes stay.",
        ),
        (
            409,
            "液体泵与油井",
            "Liquid pump and wells",
            "放在油井约 3 小格内，放入空油桶后自动抽取满油桶。每口井每天共 3 桶，手动和所有泵共用额度；泵只能抽油，不抽水。",
            "Place within 3 small cells of a well, supply empty drums and collect full ones. Each well gives only 3 drums per day across manual collection and all pumps. Water is not pumped.",
        ),
        (
            410,
            "机械臂伐木机",
            "Logging arm",
            "放在距成熟树 4 大格内，通电且润滑；旁边紧贴输出传送带，或正对入库储存机。砍树后原位补种，产出木材、树枝和树苗，投树苗可扩种。",
            "Place within 4 large tiles of adult trees; power and lubricate it. Put a belt alongside or an importing storage in front. It replants felled trees and outputs wood, twigs and saplings.",
        ),
        (
            407,
            "传送带与管道",
            "Belts and pipes",
            "箭头就是货流方向；机器后方或侧面的带也能取货。传送带运所有物品，管道只运满油桶、燃油和机油；转弯要顺向接上。",
            "Arrows show flow. Drag to lay a run. Machines output to adjacent belts at the rear or sides. Belts carry everything; pipes carry only full drums, fuel and machine oil.",
        ),
    ],
    [
        (
            412,
            "电熔炉",
            "Electric furnace",
            "通电并加机油后自动熔炼，不用煤。在面板选择金属锭配方，投入对应矿石或金属锭；每件约 6 秒，输出堵塞、断电或缺油会暂停。",
            "Power and lubricate it, then pick a bar recipe and supply ores or bars. No coal is burned. Each bar takes about 6 s; full output, blackouts or empty oil pause it.",
        ),
        (
            417,
            "自动合成机",
            "Auto assembler",
            "先选配方，再按面板原料格投料；通电润滑后按周期产出并送到邻接带或储存机。可做基础零件、设施及 1 粘土矿→1 泥土，不能试制主轴或制作全部装备。",
            "Pick a recipe and feed the listed inputs. With power and oil it crafts on a timer and outputs to a belt or storage. It makes basic parts, buildings and clay→soil, but not spindles or all gear.",
        ),
        (
            418,
            "食品加工机",
            "Food processor",
            "通电、润滑后选料理并投入面板所列食材，成品从机器输出给邻接传送带或储存机。可接在自动化农田后端；原料或输出堵塞就暂停。",
            "Power and lubricate it, choose a dish and fill its ingredient slots. Products leave to a belt or storage. It can follow automated farms; missing ingredients or a blocked output pause it.",
        ),
        (
            411,
            "谁要电，谁要油？",
            "Power and lubrication",
            "发电机、泵、采矿、伐木、电熔炉、自动合成机和食品加工机都要电；除发电机另烧燃油外，它们都耗机油。自动化农田与储存机只用电、不吃机油。",
            "Generators, pumps, miners, loggers, electric furnaces, assemblers and food processors need power. All but farms and storage also consume oil; generators burn fuel as well. Farms and storage use power only.",
        ),
    ],
    [
        (
            415,
            "集装箱",
            "Cargo container",
            "大设施，可存 200 格物品，手动存取和普通箱子一样。它本身不自动收发：必须与储存机配合，且由储存机决定进出方向。",
            "A large 200-slot store. Load it manually like a chest. It does not move goods by itself: pair it with a storage unit, which decides the flow direction.",
        ),
        (
            416,
            "储存机 · 过滤与免油",
            "Storage · Filter and no oil",
            "背面紧贴集装箱，正面接带、管或设备；只需供电，不耗机油。打开面板点背包任一物品，可设双向单品过滤；点清除恢复全部。旧档机油可点旧格取回。",
            "Back against a container, front to a belt, pipe or machine. Power only; no oil. Tap a bag item in the panel to filter both ways, Clear to reset. Old oil can be taken from its slot.",
        ),
        (
            414,
            "电缆的分层与检修",
            "Layered cables and repairs",
            "电缆每小格最多一根，按上下左右或同格叠放导电，斜角不行；普通点击会先选上层机器。空手 Shift＋左键或安卓空手开强化轻点，只回收底层电缆。",
            "One cable per small cell; it powers orthogonally or beneath a machine, never diagonally. Normal clicks hit the surface. Empty-handed Shift+LMB takes only the cable.",
        ),
        (
            396,
            "油品产量与用途",
            "Oil yields and uses",
            "一桶满油约 10 秒蒸出燃油 ×8、机油 ×12、沥青 ×3并返空桶。燃油供发电机烧 600 秒；机油每桶润滑 600 秒。沥青加沙砾可铺加速路。",
            "One full drum takes about 10 s and yields 8 fuel, 12 machine oil, 3 asphalt and an empty drum. A fuel drum powers for 600 s; an oil drum lubricates for 600 s. Asphalt and gravel make roads.",
        ),
    ],
    [
        (
            411,
            "灯语 · 读机器状态",
            "Status lights",
            "设备左上第一盏灯表示供电，第二盏表示润滑；发电机要先有燃油和机油。先看红绿与蓝橙灯，再开面板查具体缺少什么。",
            "The first lamp shows power and the second lubrication; generators need both fuel and oil. Read their colours first, then open the panel for the exact shortage.",
        ),
        (
            408,
            "机器不动 · 排查顺序",
            "Machine stopped checklist",
            "先查供电、机油、所选配方和输入，再查输出是否满、矿脉是否够近、油井是否用尽每日额度。伐木机还要贴带或入库储存机。",
            "Check power, oil, recipe and inputs. Then check full outputs, vein range and a well's daily limit. Loggers also need an output belt or importing storage.",
        ),
        (
            416,
            "储存机与物流堵塞",
            "Storage and jammed logistics",
            "装箱时相邻带要指向储存机，出箱时带要从它离开；过滤设错会让其他物品一直留在箱里。带或管塞住时右键取出在途物品再试。",
            "For import, belts face storage; for export, away from it. A wrong filter leaves other goods in the box. If a belt or pipe jams, RMB it to take the in-transit item and retry.",
        ),
        (
            404,
            "拆卸与回收工业设备",
            "Recovering machines",
            "先停料、清空输入输出并在机器面板取回旧机油，背包留空格，靠近后持任一有等级工具 Shift＋左键回收。电缆和灯的空手回收不会拆机器。",
            "Stop supply, empty inputs, outputs and the old oil slot, then recover a nearby machine with any tiered tool and Shift+LMB. Empty-hand cable or light pickup never removes a machine.",
        ),
    ],
];

pub(super) const RANCH: [[Tip; 4]; 1] = [[
    (
        429,
        "拴绳 · 牵走温和动物",
        "Lead · Walk a gentle animal",
        "工作台用 2 绳子制作，可复用。选中后左键点温和小动物牵住，右键同一只松绳；安卓轻点牵住、长按松绳。每名玩家一次牵一只，切快捷栏不松，换回拴绳可松自己的动物。",
        "Craft with 2 ropes at a bench; reusable. Select it, LMB or tap a gentle animal to lead, RMB or hold the same one to release. One per player. Switching slots keeps it; reselect the lead to release yours.",
    ),
    (
        430,
        "畜牧围栏 · 玩家自由穿行",
        "Ranch fence · Walk right through",
        "工作台用 2 木材、1 绳子做 2 段，Alt＋右键围成闭合圈。玩家可自由穿过，不挡寻路和战斗；拴着的动物可跟主人进去，松开后留在圈内，不自行跨栏。拆一段成缺口才放行，普通栅栏仍挡路。",
        "2 wood + 1 rope makes 2 sections. Alt+RMB to enclose a pen. Players pass freely; leashed animals follow in and stay when released. A gap frees them. Ordinary fences still block.",
    ),
    (
        431,
        "粘土矿 · 手采与自动采掘",
        "Clay ore · Hand or drill mining",
        "天然矿石，用石镐或更好的镐左键采，每次 3 份并会再生。通电、加机油的采矿机放在 4 大格内并选粘土矿，约每 10 秒自动产 3 份；工作台或自动合成机可用 1 矿制 1 泥土。",
        "A natural ore. Mine with a stone pick or better for 3 per harvest; deposits regrow. Put a powered, oiled quarry drill within 4 large tiles and pick clay ore for 3 every 10 s. One clay ore makes one soil at a bench or assembler.",
    ),
    (
        432,
        "耙子 · 恢复空耕地",
        "Rake · Restore empty soil",
        "工作台用 2 木材、2 石块制作，可复用。选中后右键空的已翻耕地，恢复翻耕前的泥地；不改原地形或填海层，不退材料。有作物时先收获；自动农田的种植盘不受影响。",
        "2 wood + 2 stone at a bench; reusable. RMB an empty tilled plot to restore its untilled ground. Terrain and fill stay; no refund. Standing crops block it; automated trays are unaffected.",
    ),
]];

pub(super) const PAD: [[Tip; 4]; 1] = [[
    (
        52,
        "手柄 · 移动与光标",
        "Gamepad · Move and cursor",
        "左摇杆移动角色，右摇杆移动界面光标或战斗瞄准，按下右摇杆把光标回中；菜单中两个摇杆都可移光标。支持 Windows XInput、安卓标准手柄和 macOS 扩展手柄。",
        "Left stick moves your hero; right stick moves the cursor or aims. Press R3 to centre it; both sticks move the cursor in menus. Supports XInput, Android pads and macOS extended gamepads.",
    ),
    (
        60,
        "手柄 · 互动与面板",
        "Gamepad · Interact and menus",
        "A＝确认/采集/按住拖动，X＝交互或右键，Y＝背包，B 或 Start＝返回/暂停，LB/RB＝快捷栏或翻页，L3＝海图，Select＝打开本手册。",
        "A confirms, gathers or drags. X interacts (right-click). Y opens the bag. B/Start goes back or pauses. LB/RB cycle slots or pages. L3 opens the chart. Select opens this guide.",
    ),
    (
        222,
        "手柄 · 战斗与进食",
        "Gamepad · Combat and eating",
        "RT＝普攻，LT＝重击，可按住连击；方向键上＝进食，下＝拾取（按住连续采集），左＝强化，右＝放置。伤害与冷却和键鼠一致。",
        "RT attacks and LT uses Heavy; hold to repeat. D-pad up eats, down gathers or picks up, left applies Boost and right applies Place. Damage and cooldowns match keyboard and mouse.",
    ),
    (
        414,
        "手柄 · 建造与已知限制",
        "Gamepad · Building and limits",
        "右＋X 放置，左＋A 回收设施，右＋A 旋转围挡。手柄不会触发触屏专属自动助瞄，也不能直达潮步、震潮、鱼图鉴或手动保存；这些请用触屏按钮、键盘或菜单。",
        "Right+X places, Left+A recovers structures and Right+A rotates barriers. The pad has no touch-only auto-aim and no direct Tide, Pulse, fish journal or manual save buttons; use touch, keyboard or the menu.",
    ),
]];

/// 只给需要第二套手势文案的新页面；其余新页由 guide_text 的手册替换规则处理。
pub(super) fn touch(tab: usize, page: usize, row: usize) -> Option<(&'static str, &'static str)> {
    Some(match (tab, page, row) {
        (1, 2, 0) => (
            "随身或工作台点标题切换 ×1 / ×10 / ×100 / 最大；材料或空位不足时尽量做。工作台可用 32 小格内的箱子。",
            "Tap the Handcraft or Workbench title to cycle ×1/×10/×100/Max. Workbenches use chests within 32 cells.",
        ),
        (1, 2, 1) => (
            "点拿整组，长按取半或放一件；两指长按穿戴或整组存取。销毁格只保留最近一组，长按可取回；拖入下一组才永久销毁。",
            "Tap moves a stack; hold takes half or places one. Two-finger hold equips or transfers stacks. Trash keeps the last stack; hold to restore it, dropping another replaces it.",
        ),
        (1, 2, 3) => (
            "只有创造开局的岛能切换模式。创造背包是免费物品目录，制作与建造免耗材；打开「更多 → 取样」再点物体复制，背包里也能取样。",
            "Only Creative-origin islands can switch modes. Crafting and building are free. Use More → Copy then tap an object; bag sampling copies items too.",
        ),
        (4, 1, 0) => (
            "普通栅栏、围墙和门会挡路，邻接围挡自动转角；门可点击开合。畜牧围栏不挡玩家，只约束温和动物，放置前也可在「更多 → 放置」中拖动预览。",
            "Ordinary fences, walls and gates block movement and join at corners; tap a gate to open it. Ranch fences never block players and only contain gentle animals. Drag with More → Place to preview.",
        ),
        (15, 1, 0) => (
            "放在矿脉 4 大格内，面板选矿种，通电并润滑后连续出矿。石块每批 6，煤 5～10，常见矿与粘土矿 3，稀有矿更慢；不消耗原矿点。",
            "Place within 4 large tiles of veins, pick the ore, then power and lubricate it. Stone gives 6, coal 5–10, most ores and clay 3; rares are slower. Nodes stay.",
        ),
        (15, 3, 2) => (
            "每小格最多一根电缆，上下左右或叠在设备同格可导电，斜角不行；普通点击先选上层机器。空手开「强化」轻点，只回收底层电缆。",
            "One cable per small cell; it powers orthogonally or beneath a machine, never diagonally. Normal taps hit the surface. With an empty hand, enable Boost and tap to take only the cable.",
        ),
        (15, 4, 2) => (
            "装箱时相邻带要指向储存机，出箱时带要离开它；过滤设错会让其他物品一直留在箱里。带或管堵塞时点它取出在途物品再试。",
            "For import, belts face storage; for export, away from it. A wrong filter leaves other goods boxed. If a belt or pipe jams, tap it to take the in-transit item and retry.",
        ),
        (15, 4, 3) => (
            "先停料，清空输入输出，并在机器面板取回旧机油。背包留空格，靠近后开「强化」点设备回收；空手取电缆或小灯不会拆机器。",
            "Stop supply, empty inputs and outputs and take back old oil. Leave bag space, then enable Boost and tap a nearby machine. Empty-hand cable or light pickup never removes a machine.",
        ),
        (16, 1, 0) => (
            "工作台用 2 绳子制作，可复用。选中后轻点温和小动物牵住，长按同一只松绳。每名玩家一次牵一只，切快捷栏不松，换回拴绳可松自己的动物。",
            "Craft with 2 ropes at a bench; reusable. Tap a gentle animal to lead, hold the same one to release. One per player. Switching slots keeps it; reselect the lead to release yours.",
        ),
        (16, 1, 1) => (
            "工作台用 2 木材、1 绳子做 2 段。开「更多 → 放置」拖动预览、松手围成闭合圈；玩家可自由穿过，不挡寻路和战斗。拴着的动物能跟进去，松开后留在圈内，不自行跨栏；拆开缺口才放行，普通栅栏仍挡路。",
            "2 wood + 1 rope makes 2 sections. Use More → Place, drag and release to build a pen. Players pass freely; leashed animals follow in and stay when released. A gap frees them; ordinary fences still block.",
        ),
        (16, 1, 2) => (
            "天然矿石，用石镐或更好的镐点按开采，每次 3 份并会再生。把通电、加机油的采矿采石机放在 4 大格内并选粘土矿，约每 10 秒自动产 3 份；工作台或自动合成机可用 1 矿制 1 泥土。",
            "A natural ore. Tap with a stone pick or better for 3 per harvest; deposits regrow. Put a powered, oiled quarry drill within 4 large tiles and pick clay ore for 3 every 10 s. One clay ore makes one soil at a bench or assembler.",
        ),
        (16, 1, 3) => (
            "工作台用 2 木材、2 石块制作，可复用。选中后长按空的已翻耕地，恢复翻耕前的泥地；不改原地形或填海层，不退材料。有作物时先收获；自动农田的种植盘不受影响。",
            "2 wood + 2 stone at a bench; reusable. Hold an empty tilled plot to restore its untilled ground. Terrain and fill stay; no refund. Standing crops block it; automated trays are unaffected.",
        ),
        _ => return None,
    })
}
