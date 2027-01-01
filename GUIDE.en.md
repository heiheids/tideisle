# Tide Isle Gameplay Guide

Version v0.18.35

Tide Isle is a pixel-art survival sandbox. Build a base on the spawn island, craft tools, farm, fish, explore distant islands and dungeons, and work with other players over a local network.

## Title screen and saves

- Choose **New game** on first launch. A new world asks for a save name and defaults to **New World**.
- **Characters** stores up to eight local characters.
- Choose a character at the bottom of the save screen before entering an island.
- Each character keeps a separate backpack, equipment and personal progress on each island. Characters on the same save share the island, buildings and storage chests.

## Default controls

| Action | Windows default |
| --- | --- |
| Move | `WASD` or arrow keys |
| Gather and harvest | Hold `F` |
| Bag and personal crafting | `E` |
| Island guide | `H` |
| World map | `M` |
| Eat or drink | `G` |
| Fish guide | `J` |
| Save | `F5` |
| Hotbar | `1` through `8` |
| Normal attack | `R` |
| Heavy skill | `T` |
| Tide Step | `Q` |
| Pulse | `V` |
| Chat | `Tab`, then `Enter` |
| Cancel or close | `Esc` |

Language, audio, display and controls are shared across worlds on this device. The first upgrade uses the most recent valid save. Assign Tab to Bag in the key bindings menu to swap it with Chat.

Rebind movement and actions under **Menu → Settings → Key bindings**. The mouse wheel cycles hotbar slots. Clicking the minimap or the top-bar Bag, Cast/LAN and Menu buttons opens those panels too. Watch the hint above the hotbar for your selected item or hovered structure; press `H` for the full Island guide, or open **Settings → Controls** for the quick reference. Right-click a target to interact. With “Steer with RMB drag” enabled, hold the right mouse button to follow the cursor and drag to update the destination; when disabled, right-click only walks to the clicked point.

### macOS

Use the desktop bindings above. Option replaces Alt. Control-click or a two-finger click acts as a right click. Command-click samples a block in Creative. Scroll with two fingers to cycle slots or turn pages, and pinch to zoom the chart. Command-S saves and Command-Q saves and quits. Switching away during free play pauses single-player games.

Saves are stored in `~/Library/Application Support/TideIsle/Saves`. Before replacing an old build, back up any `Saves` folder beside its executable, including inside `.app/Contents/MacOS`. See the [macOS guide](macos/README.md) for migration.

### Gamepad (Windows XInput, standard Android controllers and macOS extended gamepads)

Move with the left stick, move the cursor or aim with the right stick and press R3 to centre it. Both sticks move the menu cursor. A selects, gathers or holds to drag; X interacts like right-click; B/Start returns or pauses; Y opens the bag. LB/RB change hotbar slots or pages. RT attacks and LT uses Heavy; both can be held to repeat. D-pad up eats, down gathers or picks up, left applies Boost and right applies Place: Right+X places, Left+A recovers or uses the modified interaction, Right+A rotates a barrier or preview. L3 opens the chart and Select opens the Island guide. Use the keyboard or IME for text.

**Gamepad limits:** assist aim is touch-only; a pad user aims with the right stick. There are no direct pad buttons for Tide Step, Pulse, the fish journal or manual save; use the touch buttons, keyboard `Q`/`V`/`J`/`F5`, or the menu. While fishing, A casts and reels while X or B cancels. Menus still use stick-driven cursor input. The normal on-screen key hints are chosen for keyboard/mouse or touch, not for a connected gamepad; read the **Pad** tab in the in-game Island guide for its actual mapping.

## Achievements, Challenge and dungeons

Enable Challenge when creating a Survival or Hardcore world, or use **Menu → Achievements & Challenge** in an existing world. Only the host can switch it. Monster HP triples, damage is multiplied by five, and each monster drop is duplicated without rerolling rarity. Remaining HP percentages are preserved. Chest rewards, XP and passive animals do not change. The island shares 12 permanent milestones.

The chart hints at directions without revealing unknown terrain. Cycle through known gates starting with the nearest. A dungeon refreshes upon reentry after everyone has been away for 10 minutes of world time. Going back sooner resets the timer. Pausing single-player stops the countdown.

Tier 3 mobs drop gear 25% of the time. Of those drops, 10% are Epic or Legendary (2.5% base chance per kill). Boss gear is 50% Epic or Legendary and vault weapons remain at 60%. Each vault grants one biome rune matching the dungeon tier (I, II or III) per player per run. Challenge does not double vault rewards.

### Four modes and sealed saves

- **Relaxed:** creatures never attack and only flee when struck. Hunger and thirst still apply.
- **Survival:** the standard exploration, building and combat rules. Death drops some worn gear and carried supplies, recoverable where you fell.
- **Hardcore:** everyone on the island shares one life. **Any player's death immediately seals the whole save as read-only spectator mode.** There is no revival or further control, so choose carefully.
- **Creative:** fly freely, right-click open chart to warp, and use the bag as a free item catalog; crafting and building cost nothing. Only islands created in Creative (or switched from it to Survival) can toggle modes, and the host does so beside the bag. Switching back rescues raftless swimmers on open water. Creative and Relaxed cannot enable Challenge.

### Milestones, Challenge and dungeon loot

**Menu → Achievements & Challenge** lists 12 island milestones: place a workbench, a torch or hover lantern, till soil, place a furnace, sail with a raft, catch your first fish, catch ten species, start a generator, defeat a foe, an elite and a boss, and defeat a boss in Challenge. Unlocks are permanent even if buildings are removed. Only the host of a Survival or Hardcore island can toggle Challenge: monster damage ×5, HP ×3 and kill supplies ×2; vault rarity and rewards are unchanged.

- Teal gates are entrances; right-click up close to enter. Gold marks exits, green crosses are healing springs (once per hero per run for health or water), orange diamonds are shared-run vaults, and cyan return vaults let you leave after looting. Attacks are disabled near the entrance safe zone.
- Tier 3 normally requires Combat Lv8, a tier 4 weapon carried in your bag and 32 worn armor; tiers 1–2 are open. If that hero has unexpired death loot inside the same ruin, you may re-enter to recover it, still needing Combat Lv8. Other party members must qualify separately.
- Combat XP is personal and nearby surviving party members earn their own. Combat level caps at 12, adding 2% power and 1% defense per level. Gear grade sets affix slots and worn armor reduces damage automatically. At a furnace you can extract an affix into a rune or socket a rune into an empty slot; socketing consumes the rune and one item cannot hold duplicate elements.

## Inventory and crafting

- Common stacks hold 500; tools, gear and canteens stay separate. Click a stack then a destination cell, or drag it, to move it. Right-click or hold takes half rounded up; with a stack in hand, right-click or hold places one at a time. Shift+RMB drags whole stacks; the touch equivalent is a two-finger hold. Bag **Sort** only reorders gear and runes by level, grade or modifiers and never moves other items or the hotbar.
- A chest has Sort chest, Lock slots, Store alike and Restock. Locked cells skip sorting and automated storage. Toggle Lock slots then tap cells on touch, or Alt+LMB a cell on Windows. Deposits and restocking skip the hotbar. The **Trash** cell keeps only the most recently dropped stack: dropping another overwrites it. Right-click or hold Trash to take the last stack back before replacing it.
- Handcraft and Workbench both offer a **craftable only** filter. Click the Handcraft or Workbench title to cycle ×1, ×10, ×100 or Max; Shift+LMB crafts 10 times. Materials or space cap the real batch. Handcraft reads your bag only; a Workbench also uses chests within 32 small cells. In Creative the title becomes Creative and offers a free item catalog instead.
- Smith **Reforge / Salvage → Batch salvage** accepts multiple bag items and confirms together; worn items and hotbar slots are excluded. Bearings normally have a 30% chance. After four failed trials on a character the next succeeds; success resets that streak. Spindles have their own streak, and missing materials or space do not count as failures. See the [Industry guide](INDUSTRY.md) for lathe and assembler recipes.

On Android, move with the left stick and tap a hotbar slot to select an item. Tap to gather or hold to interact. **More → Place**, **More → Boost** and **More → Copy** are toggles; More also opens the chart, fish journal, save and help. Turn Place off before using a station. With a weapon selected, tap or hold Attack or Heavy without dragging: it automatically aims at a nearby hostile target in sight and range. Drag about 12 px to switch to manual aim; damage, cooldown and reach do not change. A hotbar weapon can be stowed intact in the bag and then salvaged with confirmation.

## Character, hunger and water

- **Red screen edges** warn that Food or Water is at or below 20%. Check the message under the bars at the top left. In Survival, either reaching zero is fatal. Eat berries for water until you have a canteen.
- **Refill:** Craft a canteen at a workbench with 1 copper bar and select it on the hotbar. Stand by the northwestern lake on the spawn island or a full basin. Right-click the water on Windows or hold it on Android. A full canteen holds 5 drinks. You cannot drink directly from the lake or fill up with seawater.
- **Eat or drink:** Select food or a nonempty canteen and press `G` or tap **Eat** on Android. On Windows you can also hold the right mouse button over your character until the action finishes, or use the corresponding hotbar key. Releasing the mouse button early cancels the action.

### Sleep, respawn, time and dishes

- Right-click or hold a nearby cottage and confirm **Sleep until dawn**. The whole island advances to the next `06:00`; crops and cooking progress, while loose ground loot may expire, so collect it first. The **last cottage where you confirmed sleep** becomes your respawn point; if it is destroyed or its safe spot is blocked, you respawn on the spawn island instead. Respawn does not choose whichever cottage is nearest.
- A full day lasts about 240 seconds and each season 5 days. The top-left status shows season, day, clock, weather and tide. The half-day tide switches between low and high roughly every minute; low tide reveals more beach forage. Rain is visual/status weather and does not change fishing weights.
- Campfires grill single ingredients; ovens cook complex dishes, and a village chef teaches each oven recipe once without taking bag space. Dishes grant temporary speed, power, defense, fishing luck or gathering buffs; repeats refresh but never multiply. Some have rare secondary buffs. Ice and chilled dishes refresh a half-rate thirst drain and do not stack. Exact values are on item descriptions.

## First steps

1. Stand near an ordinary tree. Right-click it on Windows or hold it on Android. Shake it three times at least half a second apart for one twig.
2. Gather four twigs. Press `E` or tap **Bag** and craft a workbench.
3. Select the bench on the hotbar. `Alt + right-click` nearby clear ground on Windows. On Android, enable **More → Place** and tap the ground.
4. Release `Alt` or turn Place off. Right-click or hold the bench to open it. Each stone axe, pickaxe or shovel costs 2 twigs and 3 pebbles. Split 1 stone into 3 pebbles.
5. After chopping down a tree, select a sapling and place it like a workbench on clear land. Plant one per small cell. No hoe is needed.

## Gathering, building and floors

- Click or tap a drop to walk to it and collect it. Attacks and tools take priority. Right-click walking and continuous gathering with `F` or **Gather** still work.
- On Android, enable Place, drag to preview and release to build. Release on a button or the hotbar to cancel. Light and associated spawn protection radii are triple the previous version. Light does not repel existing monsters.
- **To move a structure, recover it first.** Make room in your bag and stand near the workbench, house or other structure with any tiered tool (axe, pickaxe, shovel, hoe or fishing rod). On Windows, `Shift + left-click` it. On Android, turn Place off, enable **More → Boost** and tap the structure. Turn Boost off, select the recovered item and place it again.
- Empty chests and remove all inputs, fuel and products from furnaces. Take ingredients and finished dishes out of campfires and ovens. Move everyone off a bridge or dock first. Any tiered tool works for recovering structures: axe, pickaxe, shovel, hoe or fishing rod, not only a pickaxe. Torches, hover lanterns and a background cable are independent layers recovered by their own empty-hand gestures without taking the machine above them.
- Walls and ordinary fences join at adjacent corners. Alt+LMB on Windows toggles a barrier preview or rotates an existing barrier; on a gamepad use D-pad Right+A. Touch placement snaps and joins automatically.
- Floors prevent resource respawn on their cells and support further construction. Ordinary fences, walls and gates block movement.

## Shovels: freshwater basins vs. terrain cuts

Equip a shovel. On Android, turn Place off first.

| Goal | Windows | Android | Result |
| --- | --- | --- | --- |
| Dig a basin | Left-click | Tap | Choose open inland ground away from the coast, structures and resources. Gain 1 soil pile. The basin fills with fresh water after two in-game days. |
| Cut natural ground | Right-click | Hold with Boost off | Dig one small cell for 1 soil or sand. This does not create a freshwater basin. |
| Cut a large tile | `Shift + right-click` | Hold with Boost on | Gain 4 soil or sand. |

Right-clicking or holding with a shovel lifts floors and fill blocks first, one layer at a time. Stand outside the cut and avoid protected island centers, villages and fresh water. Place a soil pile into a basin to close it. Restore a terrain cut with soil or sand one small cell at a time.

## Farming

Search for **Stone hoe** at the workbench. Craft it with 2 wood and 2 stone. Right-click or hold clear soil with the hoe. Select a crop or seeds and click or tap a tilled cell or an automated plot to sow, without entering Place mode. Gather wild grass for seeds. Use an axe to reclaim planted berry bushes or rubber trees for a berry or sapling.

The current crops are wheat, rice, potatoes, carrots, corn, tomatoes, watermelons and pumpkins. A tomato plot yields 2–4 tomatoes and 2–4 seeds. Watermelon and pumpkin plots yield one fruit and 2–3 seeds. Powered automated farms send products to the adjacent conveyor and need no oil. Stone, copper, iron and alloy hoes till 1, 3, 5 and 9 cells respectively, skipping blocked cells. Wild grass supplies seeds and produce; check the item index for each crop's maturity time and dish values.

Craft a **rake** at the workbench with 2 wood and 2 stone. With it selected, right-click or hold an empty tilled plot to restore that cell to its untilled ground. The terrain and any fill material underneath stay unchanged, and no materials are refunded. A crop in the plot blocks raking until harvested or cleared. Automated farm trays have separate plots and are not affected.

## Ranching: leads, ranch fences and clay ore

- A reusable **lead** costs 2 ropes at the workbench. Stand near a gentle small animal, left-click it on Windows or tap it on Android to lead it. Each player leads one animal at a time. You may switch hotbar slots without releasing it; the animal follows over land and decks and never sails or teleports. Right-click the same animal on Windows, or hold the same animal on Android, to release it. Select the lead again to release your own animal. The lead releases automatically beyond 480 units, if the lead is lost, if the owner dies or if a visiting owner leaves. Stand on dry ground or a deck before releasing.
- **Ranch fences** cost 2 wood and 1 rope for 2 sections at the bench. Place them like other structures. **Players walk straight through ranch fences**: they do not block movement, pathfinding or combat. Ordinary fences, walls and closed gates still block. Ranch fences constrain gentle animals only. They must form a closed loop. A led animal follows its owner through the fence; once released inside, it stays in the enclosed area and cannot wander through the boundary. Removing a section opens a gap and lifts the restriction; closing the gap again pens the gentle animals inside.
- **Clay outcrops** are natural deposits. Mine them with a stone pick or better for 3 clay ore. Put a **quarry drill** within 4 large tiles and choose clay ore to extract 3 pieces continuously about every 10 seconds, without first depleting the node. A workbench or auto assembler converts 1 clay ore into 1 soil. Both new and existing worlds contain deposits.

## Fishing

Select a rod and left-click water to cast; distant spots are refused. Right-click or Esc cancels a cast while the line is active; touch has Reel and Cancel buttons, and a gamepad uses A to cast/reel and X or B to cancel. After a bite, hold Reel and release during a surge. Fish belong to freshwater and cold, temperate, subtropical or tropical sea groups. Available species depend on water, daylight, season and time, plus rod tier, personal fishing level and luck. Weather is display-only and does not enter fishing weights. Total catches raise fishing level up to 30, improving reeling and trophy quality; the journal records species, lengths, counts and records.

## Furnace and industry

Right-click a furnace on Windows or hold it on Android. Drag materials into the 6 input slots. The separate fuel slot accepts **coal**, not charcoal. On Windows, `Shift + right-click` also loads items. Each product consumes 1 coal and takes 3 seconds. Smelting pauses if the 6 output slots cannot fit the product and continues with the panel closed.

- Copper and iron ores produce their respective bars. Iron picks unlock tin and precious metals. Alloy picks unlock titanium and crystal. Clay ore needs only a stone pick and can also be extracted continuously by a quarry drill. Each full oil drum processed by an oil still yields 8 fuel, 12 machine oil, 3 asphalt and one returned empty drum.
- Tin ore alone will not smelt. Load 1 copper bar and 1 tin ore together to make a bronze bar. Combine 1 iron bar and 1 bronze bar for an alloy bar.
- **Oil and lubrication:** one full drum takes about 10 s to distil into 8 fuel, 12 machine oil, 3 asphalt and an empty drum. A fuel drum powers a generator for 600 s; an oil drum lubricates one oil-burning machine for 600 s. Generators, liquid pumps, miners, logging arms, electric furnaces, assemblers and food processors need oil. Automated farms and storage units need power only.
- **Cables and storage:** cables run in the background layer without reserving a cell, stacking with machines, buildings, roads and deposits. With an empty hand use Shift+LMB, or enable Boost and tap on Android, to recover only the cable. A storage unit backs onto a container and fronts a belt, pipe or machine; it needs power only. In its panel tap any bag item to filter both directions to that item, or Clear filter to restore all. Old oil left in a legacy unit can be taken from its old slot. Machine cycles, output faces and layout examples are in the [Industry guide](INDUSTRY.md) and the in-game **Industry** guide pages.

## Salvaging weapons and equipment

Put unwanted weapons, armor or charms in your bag. Visit the village smith, choose **Reforge / Salvage**, select the item (or several for batch salvage), then **Confirm salvage**. This destroys gear, returns 0–30% of materials and never returns runes. The trash slot is not a salvage station.

**Weapons can also be handled directly in the bag.** Tap a hotbar weapon and choose **Stow** to move it into an empty ordinary bag slot losslessly, preserving quality, affixes and reforges. If the bag is full it stays put. Select a normal bag weapon (not a hotbar slot); **Salvage** appears, followed by a confirmation dialog at a different position. This uses the same 0–30% material returns as smith salvage, does not return socketed runes and refuses to run without bag space. Cancel, clicking outside, or any inventory change cancels safely. This convenience entry is for weapons in non-Creative modes only; use the smith for armor, charms and bulk salvage. On touch, selecting a weapon shows only a compact bottom status bar and **Stow in bag**, so it cannot cover the action buttons; inspect full stats in the bag.

## Lighting and night

Torches, street lamps, hover lanterns and glowing shells light the island. Torches and hover lanterns live on an independent light layer: they need no building cell and never block movement. Hover lanterns and some small lights can be dragged with LMB; recover them empty-handed with Shift+LMB or enable Boost and tap on Android, no tool required. Ordinary street lamps, crystal lamps and similar fixtures follow building placement. Lit areas prevent new hostile spawns, but enemies already there may enter. Some shells give extra help at night when you are nearby: one slows thirst, another helps healing; see their item descriptions. The spawn island does not spawn hostile monsters. Daytime threats include beasts and venomous snakes; Night Beasts track players from afar.

## LAN multiplayer

From the title screen choose **LAN game**, pick a save and character, set a password and host. In-game choose **Menu → Open to LAN**. The same panel opens with the current world and character, and the game does not quit. The host can set a limit from 2 to 8 players. Visitors enter the address and password, choose a character and request access. The world keeps running during LAN play. Use the same version and stay on a trusted LAN.

## Treasure Island and tides

Low tide exposes wet sand with sea products, shells and salt. Treasure Island rolls about a 1/15 chance once per day and lasts about 10 minutes outside your current view; it is not automatically marked on the chart. Its rare finds include ancient pearls. Seasons and time also change forage and fish.

The chart has north at the top. Drag with LMB to pan and use the wheel to zoom. In Creative, right-click open chart to warp; right-click pins to rename or delete and left-click to navigate. Touch uses one-finger drag, pinch zoom, and a long hold to pin. Waystones need at least two placed stones: right-click near any one to choose another as destination, provided its landing spot is open, walkable and dry. Lists page through up to six stones and the current stone can be renamed.

## Settings and save safety

Settings include language, display mode, window resolution, sound effects, RMB-drag steering (hold-drag on touch), minimap, autosave, music volume, snap to grid, show grid, UI scale, game view range and desktop-only key bindings. Touch hides window-only and keyboard-only settings. Leisure music rotates through three tracks.

On Windows, each island has a folder named after the save under `Saves` beside the executable. Choose **Open save folder** to open the selected world’s folder or `Saves` when nothing is selected. The saves screen can export a whole island to ZIP or import a ZIP from this version; an ID collision creates a copy. Daily rotating backups are kept, but quit and copy the entire `Saves` folder, including the character roster and albums, before upgrades. Android keeps `Saves` in private app storage. A Hardcore save sealed after death cannot be resumed through ordinary loading.
