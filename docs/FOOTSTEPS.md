# 全模式人物脚步声

观光、日常和奶蛙入侵的步行角色共用八段靴子落地实录。广场及普通硬地用水泥地录音，进入图书馆大厅或侧翼后改用地砖录音。这两处声音是按游戏中的地面分区选配的拟音，录制地点均为校外。

## 录音与授权

| 用途 | 原作与作者 | 录制信息 | FoleySet 中的文件 |
| --- | --- | --- | --- |
| 馆外硬地 | [concrete_17a_boots_walk.wav](https://freesound.org/people/sturmankin/sounds/272253/) · sturmankin | ZOOM H2 在住宅地下室录制靴子踩水泥地 | `audio/00083.wav` |
| 馆内地砖 | [Footsteps on Tile](https://freesound.org/people/jtnewlin13/sounds/349865/) · jtnewlin13 | Tascam DR-60D 和 Neewer 枪式麦克风录制重靴踩地砖 | `audio/09147.wav` |

两条原作均标为 [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/)，允许剪辑、商业使用和再分发。这里的八个 `assets/foley/step-*.pcm` 剪辑也按 CC0 1.0 随源码提供。

取样来自 Wang 和 Lerch 公开发布的 [FoleySet](https://zenodo.org/records/20735877)。[作者提供的说明](https://github.com/stephenbrade/foleyset-oneshot-examples#readme)列出音频授权与预处理方式。可在压缩包的 `metadata/foleyset_metadata.csv` 中按文件名核对 Freesound 编号 272253、349865。

## 剪辑

以下时间从各自的 **FoleySet WAV 文件开头** 算起。各行依次对应文件名后缀 1、2、3、4。每个文件取一次独立落脚，保持原速。

| 文件名前缀 | 起点（毫秒） | 时长 | 高通 / 低通 | 淡出 |
| --- | --- | --- | --- | --- |
| `step-concrete-` | 955、2500、3273、4052 | 210 毫秒 | 65 / 8600 Hz | 85 毫秒 |
| `step-tile-` | 687、1270、1809、2841 | 270 毫秒 | 75 / 9000 Hz | 90 毫秒 |

对整条 44.1 kHz 单声道 WAV 用 FFmpeg 依次高通、低通、重采样至 24 kHz，再按表裁切。头部用 4 毫秒正弦平方淡入，尾部用余弦平方淡出。每段均方根幅度目标为 0.115，峰值上限为 0.89。取两种增益中较小的一个，最后乘 32767、四舍五入并写成无文件头的单声道 16 位有符号小端 PCM。八段合计 92,160 字节。

## 触发与复测

脚步跟随碰撞结算后的行走相位，每前进半个步态周期触发一次，按顺序轮换四段录音，并以确定性的轻微速率变化避免机械循环。冲刺更响，蹲行更轻。落地冲击只在真实的空中到地面转换时播放一次。索降、跳跃腾空、攀爬、游泳、载具和匍匐期间不播放鞋底触地音。暂停或打开地图时清除待播步点，恢复后从下一步继续。进入普通步行后才懒加载音频输出，主菜单不会提前占用音频设备。

可运行 `cargo test music::footsteps`，检查 30、60、144Hz 下的步数、日常与观光模式、暂停与跳跃后的恢复，以及图书馆门内外的素材切换。
