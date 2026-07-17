# NetHack 探险日志 2

## 角色信息
- 角色: 女武神 (Valkyrie) / 矮人 / 守序
- 名字: Agent the Stripling
- 神明: Tyr
- 初始属性: St:18 Dx:14 Co:17 In:8 Wi:10 Ch:7
- 起始状态: HP 18/18, Pw 1/1, AC 6, XP等级1
- 起始伙伴: kitten

---

## 本局策略
- 沿用上一局经验: 遇到 raven、floating eye、giant beetle、soldier ant、killer bee、nymph 等高风险怪时，不默认近战。
- HP 低于 50% 且敌人仍贴身时，优先撤退、关门、上楼、祈祷或试用魔杖。
- 未鉴定魔杖不再一直带进墓碑；中高威胁战斗时尽早试用。
- 新鲜普通动物尸体可作为食物；僵尸、恶魔、毒虫、腐烂尸体和不确定来源继续谨慎避开。
- 不随便穿戴未知护甲，避免再被诅咒装备拖累。

---

## Dlvl:1 开始
- 起始房间在南部区域，英雄位于约 (43,19)，kitten 在北侧相邻位置。
- 起始装备: +1 dwarvish spear、+0 dagger、+3 small shield、2 food rations、oil lamp。
- 起始房间内发现上行楼梯 `<` (约 43,19)、陷阱 `^` (约 36,17)、西侧上锁门；东侧暗走廊通向东部房间。
- 东部房间发现下行楼梯 `>` (约 55,10)，房内有 grid bug，由 kitten 缠斗后疑似清理。

### Dlvl:1 完成 (HP 18/18, XP等级1)
- 探索了起始房间、东侧暗走廊、东部下楼梯房间和走廊分支。
- 西侧上锁门尝试踢开失败，短暂伤到右腿并使 Dx 从 14 降到 13；等待后腿伤恢复，Dx 回到 14。以后没有开锁工具时不连续踢门。
- 本层未拾得金币或额外物品；仍持有初始装备和 2 份口粮。
- 下行楼梯位于东部房间 (约 55,10)；下楼前状态 HP 18/18、AC 6、XP等级1。

---

## Dlvl:2 开始
- 出生在东南/东侧小房间，位置约 (75,15)，上行楼梯应在脚下附近。
- 房间内可见武器 `)` (约 69,16)、工具 `(` (约 70,16) 和一个未知 `\`` (约 76,16)。
- 当前状态: HP 18/18、AC 6、XP等级1、金币 $0；kitten 暂未在视野内。

### 探索记录
- 起始房 east side 出口通向短 dead-end corridor；搜索后未发现 secret continuation。期间 Hungry，吃掉 1 份 food ration，解除饥饿。
- 起始房 north wall 有 closed door；第一次 `open n` 失败，第二次打开成功，进入 north corridor。
- north corridor 另一扇门是 booby-trapped door；打开后爆炸，HP 40/40 -> 39/40，并短暂 Stun。等待后 Stun 解除。
- 门后小 north room 内出现 leprechaun `l`；一开始误按 lizard/newt 类处理。近战命中后 leprechaun 反击并偷走金币，金币 $104 -> $22，随后 teleport 消失，未能追回。
- north room 内拾得 $19，金币回到 $41。当前 HP 40/40、Pw 7/7、AC 6、XP等级4，无 Hunger/负重异常。
- north room west side 通向 corridor；向 south 走到 dead end 后搜索发现 hidden door。
- hidden door 后是 southwest room，门后出现 giant ant。尝试关门失败，giant ant 咬击；随后近战击杀，HP 40/40 -> 32/40。
- southwest room 内发现下行楼梯 `>`；当前位于 room doorway/inside，状态 HP 32/40、Pw 7/7、AC 6、XP等级4、金币 $41，无 Hunger/负重异常。准备检查安全后从 `>` 下到 Dlvl:8。
- 下楼前 southwest room 又出现 `s`（spider 类）在楼梯附近；未主动交战，直接从 `>` 下楼。

---

## Dlvl:8 / 主地牢开始
- 从 Dlvl:7 southwest room 的 `>` 下到 Dlvl:8；下楼后用 `look` 确认脚下为回 Dlvl:7 的上行楼梯 `<`。
- 起始状态: HP 33/40、Pw 7/7、AC 6、XP等级4、金币 $41；无 Hunger/负重异常。
- 起始房间安静，无可见怪物。
- 房内东侧有未知 armor `[`，暂不穿戴。
- 房间 south-west/west side 有 closed door `+`，另有 west-side opening/corridor 可能可探索。

### 探索记录
- 从起始房 west corridor 进入小 junction，向 west dead end 搜索出 hidden door。
- hidden door 后为 west room；房内有下行楼梯 `>`、武器 `)`、rock piercer `p` 和 `F`。另有 D8 起始房未知 armor `[` 仍未处理。
- rock piercer 堵住 doorway/路线，近战击杀；HP 37/40 -> 31/40，击杀后约 32/40。rock piercer corpse 留下，暂不吃。
- 当前状态: D8 west room doorway 附近，HP 32/40、Pw 7/7、AC 6、XP等级4、金币 $41，无 Hunger/负重异常。可见 `>` 在 west room 内，`F` 仍在房间更西侧。
- D8 west room 未清理 `F`，直接从 `>` 下楼到 Dlvl:9。遗留物: D8 起始房未知 armor `[`、west room weapon `)`、rock piercer corpse `%`、`F`。

---

## Dlvl:9 / 主地牢开始
- 从 Dlvl:8 west room 的 `>` 下到 Dlvl:9。
- 起始状态: HP 32/40、Pw 7/7、AC 6、XP等级4、金币 $41；无 Hunger/负重异常。
- 起始房间内可见 `d` 类怪物在 southeast 方向、`*` item 在更南/东南侧。
- 当前计划: 先处理/确认可见 `d`，避免被贴身围攻后再探索房间和出口。
- 等待后 `d` 类怪物贴到 east 侧；近战数次，HP 32/40 -> 30/40，随后怪物不再可见（可能被击退/逃走/消失，未明确尸体/击杀信息）。
- 拾取房间内 `*`: `x - a green gem`；房间 `<` 回 Dlvl:8，east door 通向 corridor。
- Inventory check: 无魔杖；食物为 `d - 2 uncursed food rations`、`v - an uncursed partly eaten food ration`；紧急选项主要是撤退/祈祷/未知药水或卷轴。
- 当前在 D9 east door 外 corridor junction，HP 32/40、Pw 7/7、AC 6、XP等级4、金币 $41。
- 继续沿 east corridor 探索，遇到 `a` 类怪物贴身堵住回楼梯路线；第一只确认为 killer bee。近战击杀 1 只 killer bee，但随后仍有 `a` 贴身，HP 因连续 stings 降到 24/40。
- 尝试用 dust engraving `Elbereth` 迫使 killer bee 逃离；输入过程中又被 sting，HP 降到 15/40。完成 `Elbereth` 后提示 `The killer bee turns to flee.`，脚边出现 killer bee corpse `%`。
- 低血尝试向 west 撤回 D9 起始房/upstairs，但 corridor 中又有 `a`/giant ant 阻路。移动/碰撞触发战斗，提示 `You hit the giant ant! The giant ant bites!`，HP 15/40 -> 0/40。
- 死亡确认: `You die...`，墓碑显示 `killed by a giant ant`。
- Death inventory 识别: `m` 是 blessed scroll of enchant weapon；`q` 是 uncursed potion of healing；`n` potion of enlightenment；`o` potion of restore ability；`s` potion of monster detection；`u` potion of water；`g` 是 uncursed locked large box，内含 1 uncursed food ration 和 4 uncursed potions of healing；`l`/`x` 是 worthless glass。
- 死亡数据: Dungeons of Doom Dlvl:9，score 1033，2011 moves，XP等级4，149 XP（离等级5差 11 XP），最大 HP 40，AC 6，金币 $41，33 creatures vanquished。
- 向西拾物时触发 pit 陷阱，HP 从 18 降到 12；陷阱确认位于约 (73,16)，之后绕行。
- 拾得 8 支 orcish arrows 和一个 large box；当前背包未显示负重。
- 等待恢复到 HP 14/18；房间北侧出现 `:` 类小怪，暂未交战。
- 后续清理/避开多个低风险怪物，包括 newt、grid bug、jackal/sewer rat 一类小怪；期间 HP 曾降到约 13/18，之后恢复。
- 拾得 `h - a scroll labeled HAPAX LEGOMENON`，未读。
- 发现中央小陷阱房，陷阱位于约 (53,6)，后续绕行。
- 发现 fountain 房，喷泉 `{` 位于约 (51,14)，未饮用。
- 发现西部房间，拾得 $3；房间内有 dust/graffiti，读到类似 `This is a pi??`。西部房间未发现下行楼梯。
- 使用 oil lamp 辅助照明搜索；后续在 vault 等待时已尝试关闭以省油。
- 因 Hungry，在走廊尝试吃 sewer rat corpse，提示 `You feel sick`，HP 从 18/18 降到 15/18，仍未解除饥饿；随后吃掉 1 份 food ration，解除饥饿。教训: 不再赌不明/可能变质尸体，尤其已有口粮时。
- 东北房间周边多次搜索未发现密门；房内有 goblin corpse，检查后未见下楼梯。
- 起始/upstairs 房间内的 `\`` 确认为 dust writing，读到类似 `a| ac  r?um`，不是物品或楼梯。
- 在起始/upstairs 房间南墙搜索出 secret door，打开后继续搜索发现 hidden passage。
- 沿 hidden passage 向南触发 teleport trap，被传送进 vault；未主动拿 vault gold，等待后 guard 出现。
- vault guard 询问身份，回答 `Agent` 后不认可，并要求 drop gold；已丢弃身上 $3 后跟随 guard 从临时通道离开 vault。当前金币 $0，vault 金未拿。
- vault escort 后 NetHack 报 `Program in disorder` / `newsym` 调试提示；连续 More 后输入仍可用，暂未保存重载。
- 回到 vault 西侧临时通道后继续搜索/探索，击杀 grid bug 并升到 XP等级2；之后又清理/驱散若干低风险 `x`/`:` 小怪。
- 西南分支连接到新的 southwest room；房内发现下行楼梯 `>`，位于约 (17,11)。

### Dlvl:2 完成前状态
- 当前位于 southwest room 东侧 doorway 附近，房内可见下行楼梯 `>`。
- 状态: HP 24/24、Pw 3/3、AC 6、XP等级2、金币 $0。
- 已知危险: pit 约 (73,16)、小陷阱房陷阱约 (53,6)、vault teleport/hidden passage、vault 区域不要拿金。
- 已知物品: 8 支 orcish arrows、large box、scroll labeled HAPAX LEGOMENON；1 份 food ration 剩余；oil lamp 持有。
- 下一步: 快速确认 southwest room 安全后从 `>` 下到 Dlvl:3。

---

## Dlvl:3 开始
- 从 Dlvl:2 southwest room 下楼进入小起始房。
- 起始状态: HP 24/24、Pw 3/3、AC 6、XP等级2、金币 $0。
- 背包确认: `a` +1 dwarvish spear、`b` +0 dagger、`c` uncursed +3 small shield、`d` 1 uncursed food ration、`e` uncursed oil lamp、`f` 8 orcish arrows、`g` large box、`h` scroll labeled HAPAX LEGOMENON、`j` orcish dagger。
- 房间内可见一个 `%`，位于西北侧约 (17,4)，来源未知，暂未吃。
- 可见门/出口: west door 约 (14,4)、east door 约 (19,4)、southwest door 约 (15,6)。
- 当前计划: 逐门探索，继续避免未知尸体/喷泉/装备风险；若 HP 低于半血则撤退处理。

### 探索记录
- 起始房 `%` 确认为 food ration，已拾取；food ration 总量随后增至 2。
- east door 外长走廊通往东侧 food room；途中油灯已确认关闭，不继续耗油。
- food room 内拾得 lichen corpse、$10 和 2 份 food rations；当前安全食物储备充足。
- food room 东侧连到 eastern room；房内发现下行楼梯 `>`、$16 和 peaceful hobbit。已拾得 $16，当前金币 $26；与 hobbit 交谈，信息为 `The hobbit asks you about the One Ring.`，未攻击。
- 回到 food room 附近遇到 shrieker `F`；用 readied orcish dagger 投掷击杀并拾回 dagger。地上另有 wooden shield，未拾取/未穿戴，避免未知诅咒装备风险。
- 从起始房 west door 探到 southwest altar room；房内有多个 altar glyph，当前确认其中一个是 Odin 的 neutral altar。
- 在 neutral altar 上测试 `h - scroll labeled HAPAX LEGOMENON` 和 `g - large box`。结果: large box 为 uncursed，scroll labeled HAPAX LEGOMENON 为 cursed。
- 已拾回 uncursed large box；cursed scroll labeled HAPAX LEGOMENON 留在 Odin altar 上，暂不读、不带走。
- 当前状态约: HP 24/24、Pw 3/3、AC 6、XP等级2、金币 $26；Dlvl:3 尚未完成。
- 起始/upstairs 房 south door 初次打开时 resisted，随后打开成功；这条 south connector 通向下方新区域。
- connector 上遇到 giant rat；近战击杀后升到 XP等级3，称号变为 `Agent the Skirmisher`，HP/Pw 提升到 34/34、6/6。
- south connector 通向 lower room；房内发现另一处下行楼梯 `>` 和 $3。已拾取 $3，当前金币 $29。
- lower room 的 east corridor 通向一个 east-branch rectangular room；房间东门打开后连接回已知 food-room/wooden shield 附近走廊，确认 Dlvl:3 主体连通。
- Dlvl:3 当前确认有两处下行楼梯: eastern room 的 `>`（靠 peaceful hobbit/早先 $16 房）和 lower room 的 `>`（south connector 下方）。其中一处很可能是 Gnomish Mines 分支楼梯，另一处是主地牢下楼梯；下楼前需确认状态并记录选择。
- 当前遗留物: cursed scroll labeled HAPAX LEGOMENON 留在 Odin neutral altar；wooden shield 留在 food-room/走廊附近；large box 已确认 uncursed 但仍未打开。

### Dlvl:3 完成前状态
- 当前位于 east-branch room 与 food-room corridor 的连接处附近，已基本完成本层可见区域连通确认。
- 状态: HP 34/34、Pw 6/6、AC 6、XP等级3、金币 $29。
- 食物: 已拾得多份 food ration 和 lichen corpse，暂未出现饥饿压力。
- 下一步: 回到 lower room 的 `>` 或 eastern room 的 `>` 选择下楼；倾向先走可疑分支楼梯探索更多资源，但若压力过高则立即撤退回 Dlvl:3。

---

## Dlvl:4 / Mines? 开始
- 从 Dlvl:3 lower room 的 `>` 下楼，状态栏显示 Dlvl:4；地形为 cave-like 小区域，疑似 Gnomish Mines 分支。
- 下楼后状态: HP 34/34、Pw 6/6、AC 6、XP等级3、金币 $29。
- 起始附近有相邻 `G`。使用 `chat e` 后提示 `The gnome grunts.`，随后 gnome 移到东南相邻/近邻位置，未攻击；暂按可能 peaceful 处理，不主动攻击。
- 使用 `look` 确认当前脚下为 `branch staircase up to the Dungeons of Doom`，因此 Dlvl:4 确认为 Gnomish Mines 分支入口；可直接上楼撤回 Dlvl:3 lower room。
- 当前计划: 先确认上楼位置/周边安全，再谨慎探索；若出现多只敌对怪、远程火力或 HP 明显下降，撤回 Dlvl:3。

### 探索记录
- 入口附近的 gnomes 多次靠近但未攻击，暂按 peaceful 处理并避免误伤。
- 西侧/入口 pocket 中出现 hostile giant bat；近战击杀，未损失 HP。留下 giant bat corpse，未食用。
- 从入口东南方向进入较大的 Mines cavern；可见若干 `*`（石头/宝石类未确认物）、一个 `G`、一个 `h`，以及本层下行楼梯 `>`（在 cavern 东侧）。
- 当前状态仍为 HP 34/34、Pw 6/6、AC 6、XP等级3、金币 $29。
- 在 cavern 中拾得 `l - a yellow gem`；未出现 Burdened，继续携带。
- 继续向东/东北探索，多个 `G`/`h` 仍未攻击，继续按 peaceful 处理并避免误伤。
- Mines Dlvl:4 东侧 pocket 已初步探明；仍可见本层 `>`，但暂未下去。当前仍 HP 34/34。
- 东侧 pocket/alcove 基本探完；未见敌对压力，`G`/`h` 均未攻击。
- 从 Mines Dlvl:4 的 `>` 下楼到 Dlvl:5；下楼前状态 HP 34/34。

---

## Dlvl:5 / Mines 开始
- 从 Mines Dlvl:4 下到 Dlvl:5，脚下为回到 level 4 的上行楼梯 `<`，已用 `look` 确认 `There is a staircase up to level 4 here.`
- 起始状态: HP 34/34、Pw 6/6、AC 6、XP等级3、金币 $29。
- 起始视野中有大量 `G` 和一个 `h`；目前没有受到攻击，但密度明显高，需避免误伤和平怪，也要防止被敌对怪包围。
- 可见一处 `*` 在南侧/东南侧；尚未拾取。
- 当前策略: 先围绕上行楼梯附近小范围探查；若任何 `G`/`h` 变敌对或 HP 降到明显危险区间，立即回上楼到 Mines Dlvl:4。

### 探索记录
- 在上行楼梯上等待一回合，周围 gnomes 未攻击，初步判断大量 `G` 多数和平。
- 向东/北小范围探索时遭遇 hostile bugbear；第一击命中但 bugbear 连续反击，HP 34/34 -> 26/34 -> 20/34 -> 16/34。
- 按 HP < 50% 撤退策略，停止硬拼并回到上行楼梯；撤退途中成功上楼回 Mines Dlvl:4，随后继续回到 Dlvl:3 lower room。
- 当前安全位置: Dlvl:3 lower room 的 branch staircase/下楼点附近；状态约 HP 20/34、Pw 6/6、AC 6、XP等级3、金币 $29。
- 教训: Mines Dlvl:5 bugbear 对当前 AC 6/XP3 威胁明显，后续不要在 HP 低于半血时继续换血；可考虑先走主地牢或回安全层恢复。
- 回到 Dlvl:3 后短暂等待恢复，未受打扰；HP 20/34 -> 31/34。
- 当前决策: 暂缓继续深入 Mines，改走 Dlvl:3 eastern room 的另一处 `>`，优先探索主地牢路线。

---

## Dlvl:4 / 主地牢开始
- 从 Dlvl:3 eastern room 的 `>` 下楼，进入主地牢 Dlvl:4；下楼前 HP 已恢复到 34/34。
- 起始房间内有上行楼梯 `<`，已用 `look` 确认回到 Dlvl:3 的路线。
- 房内拾得 `m - a scroll labeled KERNOD WEL`；未读，先携带。
- 同房无可见怪物；当前状态 HP 34/34、Pw 6/6、AC 6、XP等级3、金币 $29。

### 探索记录
- 从起始房北侧进入 fountain room，发现 fountain `{`；未饮用。
- fountain room 西侧/西北 corridor 有多个 boulder，需要推动通过；推动过程中未受伤。
- 进入 boulder corridor 后出现 Hungry；吃掉背包里的 lichen corpse，提示 `This lichen corpse tastes okay. You finish eating the lichen corpse.`，饥饿解除，保留 4 份 food ration。
- boulder corridor 西侧发现小房间，房内有下行楼梯 `>`、$4 和 `o - a purple-red potion`。已拾取 $4 和 purple-red potion；当前金币 $33，potion 未鉴定、未饮用。
- 小房间南门打开后接一条 corridor，继续通往 southwest room；southwest room 当前可见范围内无怪、无物品。
- 当前状态: HP 34/34、Pw 6/6、AC 6、XP等级3、金币 $33；无 Hunger/负重异常。
- 当前已知路线: southwest room/corridor 可回到西侧小房间，小房间内的 `>` 可继续下到主地牢下一层；东侧起始房 `<` 可回 Dlvl:3。

---

## Dlvl:5 / 主地牢开始
- 从 main Dlvl:4 西侧小房间的 `>` 下到 Dlvl:5；下楼前状态 HP 34/34、无 Hunger。
- 下楼后听到 `You hear the chime of a cash register.`，说明本层某处有 shop/商店相关声音；尚未看到 shopkeeper 或商店入口。
- 起始房间内有上行楼梯 `<`（回 Dlvl:4）、fountain `{`、altar `_` 和一个工具 `(`。
- `look` 确认 altar 为 `altar to Loki (chaotic)`；Agent 是 lawful/Tyr，暂不 offer/pray/convert，仅记录位置。若需要 beatitude check，优先考虑回 Dlvl:3 的 Odin neutral altar。
- 当前状态: HP 34/34、Pw 6/6、AC 6、XP等级3、金币 $33；无可见怪物。

### 探索记录
- 起始房南侧工具 `(` 拾起后确认为 `p - a chest`，提示 `You have a little trouble lifting` 并进入 Burdened。
- 因 chest 过重，立即在起始房南侧放下，提示 `Your movements are now unencumbered.`；当前不携带该 chest。
- 起始房北侧出口连到 corridor，再进入 north room。
- north room 内发现多个物品/静物: 黑色药水、murky potion、large box、kobold leader statue。拾取黑色药水得到 `q - a black potion`；拾取 murky potion 得到 `s - a murky potion`；两瓶均未饮用。
- north room 的 large box 拾起后过重，立即放回原地；kobold leader statue 未拾取。
- north room 顶部有可见 `#`/墙边 corridor 但从室内 north 方向暂未成功进入，`open n` 和短搜索未解决；暂不强行处理。
- 当前状态: HP 34/34、Pw 6/6、AC 6、XP等级3、金币 $33；无 Hunger/负重异常。
- 当前遗留物: Dlvl:5 起始房 chest、north room large box、kobold leader statue；D5 fountain 未饮用，Loki chaotic altar 未使用。
- north room 西侧开口通向 west corridor，并连接到 west room。
- west room 内发现另一处下行楼梯 `>` 和武器 `)`；拾取武器后确认为 `t - a corroded aklys`，未装备。
- west room 当前无可见怪物；下楼前状态 HP 34/34、Pw 6/6、AC 6、XP等级3、金币 $33。

---

## Dlvl:6 / 主地牢开始
- 从 Dlvl:5 west room 的 `>` 下到 Dlvl:6；下楼前 HP 34/34。
- 起始房间内可见 potion `!`、gold `$`、east closed door `+` 和 west/open side doorway。
- 起始状态: HP 34/34、Pw 6/6、AC 6、XP等级3、金币 $33；无可见怪物，无 Hunger/负重异常。

### 探索记录
- 起始房内拾取可见 potion，背包中确认为 `u - a clear potion`；同房 gold `$3` 已拾取，金币 $36。
- 起始房 east closed door 打开成功，连到 east/northeast corridor；未见敌人。
- east/northeast corridor 通向一个小 northeast room，房内无怪，发现并拾取 $3；当前金币 $39。
- northeast room 基本探明，除已拾取 gold 外无物品/怪物。
- 返回 corridor 途中出现 newt `:`，近战击杀；HP 曾 34/34 -> 33/34，随后恢复到 34/34。
- 途中出现 Hungry；吃 1 份 uncursed food ration 后解除饥饿。当前 food ration 预计剩余 3 份。
- 起始房 west/open side doorway 通往 west corridor，再连接到 larger west room；房内发现 $29，已拾取，当前金币 $68。
- larger west room 当前可见范围内无怪、无物品；尚未发现新的下行楼梯。
- 当前状态: HP 34/34、Pw 6/6、AC 6、XP等级3、金币 $68；无 Hunger/负重异常。
- 在 larger west room 搜索 hidden exit 时被 hill orc 打断；hill orc wielded a scimitar，近战击杀，HP 未明显受损。
- hill orc 掉落 $16、scimitar、orcish helm、plate mail；只拾取 $16，金币到 $84。scimitar/helm/plate mail 留在地上，暂不穿戴未知护甲，避免诅咒装备和负重。
- 随后另一只 hill orc 靠近到北侧相邻位置；近战击杀，期间 HP 约 34/34 -> 32/34，击杀后升到 XP等级4，HP/Pw 上限提升到 40/40、7/7。
- 当前状态: HP 39/40、Pw 7/7、AC 6、XP等级4、金币 $84；无 Hunger/负重异常。北侧地上有 hill orc corpse，暂未食用。
- 继续沿 west room 北侧 corridor 探索，遭遇另一只 hill orc/`o`，使用 corridor chokepoint 等待其靠近后击杀；未明显受伤。
- 该 corridor 掉落 orcish helm 和 $20；只拾取 $20，金币到 $104，orcish helm 留在地上，继续避免未知护甲。
- 北侧 corridor 确认回连 D6 起始/upstairs room；D6 可见区域形成 loop，但一开始未见下行楼梯。
- 在起始/upstairs room 和 northeast room 多次搜索未发现 secret door；后来继续向 northeast room 东侧探索，发现本层下行楼梯 `>` 位于 far east side。
- northeast room 东侧遇 kobold zombie，HP 40/40 -> 37/40，近战击杀；不食用僵尸尸体。当前可见一个 `r` 在 west corridor、一个 `f` 在 room 内西侧，均未贴身。
- 当前状态: 位于 Dlvl:6 northeast room far east，`>` 在东侧相邻；HP 38/40、Pw 7/7、AC 6、XP等级4、金币 $104；无 Hunger/负重异常。准备从 `>` 下到 Dlvl:7。

---

## Dlvl:7 / 主地牢开始
- 从 Dlvl:6 northeast room far east 的 `>` 下楼到 Dlvl:7；下楼后用 `look` 确认脚下为回 Dlvl:6 的上行楼梯 `<`。
- 起始状态: HP 39/40、Pw 7/7、AC 6、XP等级4、金币 $104；无 Hunger/负重异常。
- 起始房间为安静 rectangular room；无可见怪物或物品。
- 房间 southwest 有 fountain `{`，暂不饮用。
- 房内有 dust writing/engraving 类 `\``，暂未读。
- 当前可见出口疑似在 east/northeast side；下一步谨慎探索 D7。

---

## 死亡总结
- 死亡地点: The Dungeons of Doom Dlvl:9。
- 死因: killed by a giant ant。
- 最终成绩: 1033 points，2011 moves，41 gold。
- 最终角色: Agent the Skirmisher，level 4 dwarven lawful Valkyrie，HP 0/40，Pw 7/7，AC 6。
- 击杀数: 33 creatures，包括 4 hill orcs、1 killer bee、1 giant ant、1 rock piercer、1 giant bat 等。
- 关键失误: 在 D9 corridor 中遭遇 killer bee/ant 群后继续近战和撤退太晚；HP 已降到 15/40 时尝试穿过可能仍有 `a` 类怪物的 corridor，最终被 giant ant 阻路咬死。
- 关键遗漏: 身上 `q` 实为 uncursed potion of healing；携带的 locked large box 内还有 4 uncursed potions of healing，但生前未识别/未打开/未使用。
- 下一局教训: D9 的 `a` 类怪物必须按群体威胁处理；一旦确认 killer bee 或多只 ant/bee 出现，HP < 25 时优先喝未知药水中最可能的 healing、祈祷、或退回 Elbereth 方格，不要尝试硬穿 corridor。
- 下一局教训: 已确认 uncursed 的 box 不应长期不开；有安全地点/altar 后应尝试打开或处理容器，尤其在没有 wand/armor upgrade 的局里。
- 下一局教训: `Elbereth` 有效迫使 killer bee flee，但应更早使用；不要等到连续 miss 后低血再用。
