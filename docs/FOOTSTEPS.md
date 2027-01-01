# 全模式人物脚步、跳落和涉水

玩家的移动音效由桌面和网页共用。广场铺装、沥青路、图书馆室内、草坪和运动场地使用不同的拟音。素材为校外录音和音效库剪辑，运动场使用软底接触和硬地擦步分层模拟。

## 录音与授权

| 用途 | 原作与作者 | 录制信息 | FoleySet 中的文件 |
| --- | --- | --- | --- |
| 馆外硬地 | [concrete_17a_boots_walk.wav](https://freesound.org/people/sturmankin/sounds/272253/) · sturmankin | ZOOM H2 在住宅地下室录制靴子踩水泥地 | `audio/00083.wav` |
| 馆内地砖 | [Footsteps on Tile](https://freesound.org/people/jtnewlin13/sounds/349865/) · jtnewlin13 | Tascam DR-60D 和 Neewer 枪式麦克风录制重靴踩地砖 | `audio/09147.wav` |

以上两条原作和下方新增音效均标为 [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/)。`assets/foley/step-*.pcm` 各剪辑按 CC0 1.0 随源码提供。

取样来自 Wang 和 Lerch 公开发布的 [FoleySet](https://zenodo.org/records/20735877)。[作者提供的说明](https://github.com/stephenbrade/foleyset-oneshot-examples#readme)列出音频授权与预处理方式。可在压缩包的 `metadata/foleyset_metadata.csv` 中按文件名核对 Freesound 编号 272253、349865。

## 剪辑

以下时间从各自的 **FoleySet WAV 文件开头** 算起。各行依次对应文件名后缀 1、2、3、4。每个文件取一次独立落脚，保持原速。

| 文件名前缀 | 起点（毫秒） | 时长 | 高通 / 低通 | 淡出 |
| --- | --- | --- | --- | --- |
| `step-concrete-` | 955、2500、3273、4052 | 210 毫秒 | 65 / 8600 Hz | 85 毫秒 |
| `step-tile-` | 687、1270、1809、2841 | 270 毫秒 | 75 / 9000 Hz | 90 毫秒 |

对整条 44.1 kHz 单声道 WAV 用 FFmpeg 依次高通、低通、重采样至 24 kHz，再按表裁切。头部用 4 毫秒正弦平方淡入，尾部用余弦平方淡出。每段均方根幅度目标为 0.115，峰值上限为 0.89。取两种增益中较小的一个，最后乘 32767、四舍五入并写成无文件头的单声道 16 位有符号小端 PCM。八段合计 92,160 字节。

## 其他接触层

以下起点按解码为单声道、重采样到 24 kHz 后的原始时间计算，数字顺序与文件后缀对应。新增 13 段共 143,040 字节。播放器只读取内嵌的 16 位小端 PCM。

| 文件前缀 | 来源与原文件 | 起点 / 时长（毫秒） | 通带（Hz） | 淡入 / 淡出（毫秒） |
| --- | --- | --- | --- | --- |
| `step-grass-` | Anthousai [footsteps - pasture 01.wav](https://freesound.org/people/Anthousai/sounds/398775/) 的公开高质量预览，近距离短草地脚步 | 2710、4320、7610、9820 / 各 251 | 88–7550 | 10 / 96 |
| `step-sole-` | Kenney [Impact Sounds](https://kenney.nl/assets/impact-sounds)，`footstep_carpet_001.ogg`、`003` | 0 / 各 115 | 48–2600 | 1 / 51 |
| `step-scuff-` | Kenney [RPG Audio](https://kenney.nl/assets/rpg-audio)，`footstep04.ogg`、`09` 中的擦步 | 65、43 / 各 151 | 480–8600 | 7 / 66 |
| `step-cloth-` | Kenney RPG Audio，`cloth2.ogg`、`cloth3.ogg` | 34、15 / 各 222 | 165–8000 | 14 / 85 |
| `step-splash-` | rubberduck [Water and Slime SFX](https://cc0-sounds.exi.software/collection/40-cc0-water-splash-slime-sfx/)，`splash_02.ogg`、`08`、`13` | 15、25、20 / 270、285、445 | 150–6800、118–9450、118–9450 | 4、3、3 / 106、94、94 |

OGG 取自 [CC0 Sounds](https://cc0-sounds.exi.software/) 对应素材包。采用二阶 Butterworth 滤波，先高通再低通，起止用正弦平方和余弦平方淡入淡出。软底、擦步、衣料、水声的目标均方根幅度分别为 0.117、0.084、0.105、0.105 至 0.106，峰值限制在 0.88。草地使用二阶带通，按 `0.87 × tanh(0.13 × x / RMS)` 柔化草叶瞬态。最后乘 32767 并四舍五入。

## 触发与复测

- `traversal::Motion` 仅在真正蹬地时记录起跳点。起跳叠加前掌、擦地和衣料，坠下台阶没有起跳声。落地使用接触平面的垂直速度，双脚错开 24 至 46 毫秒，另有低通软底冲击层。攀爬完成有轻微踩稳声。入水和画面水花共用一次事件。
- `music/footsteps.rs` 跟随碰撞结算后的半步态周期，蹲行衰减，冲刺增加衣料声。水深达到 0.62 时改用双腕划水相位。静止、匍匐、腾空、乘车、索降不触发普通步点。暂停、地图和静音会消费当帧事件，恢复后不会补播。
- `music/footsteps/surface.rs` 只在接触时查询相交的静态网格块，按三角形实际高度取脚下最高表层。草坪、沥青取材质标识，运动场取原始面色并跳过标线。未知地面沿用普通铺装。雨天根据天气过渡强度混入短水声，馆内和探测到顶盖处保持干声。
- `music/footsteps/voice.rs` 将同一动作的各层混入一条单声道音轨，轮换左右脚取样，并小幅改变速率、音量和擦地延时。跳落和水声沿用同一音量与静音设置。
- `music.rs` 通过与骑行动画相同的车辆标识区分脚踏车和电动自行车。脚踏车使用合成胎噪和轻微链条声，电动自行车保留电机音。两者与索降直升机共用一个循环声道，切换时清除上一个循环缓冲区。

运行 `cargo test --locked --release music::footsteps` 核对实际地图取样、30/60/144 Hz 的步数和跳落、静音恢复、入水和划水、强弱层次及输出峰值。用当前构建替换测试目录的 `web/nanhu.wasm`，运行 `node tools/test_web_touch.cjs` 检查真实 Web Audio 启动的触屏跳落和移动声音。
