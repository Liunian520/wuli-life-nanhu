# 刀具动作拟音

出刀、翻柄、扣合与停转采用两把真实刀具的操作录音。挥击的风声由竹棒挥动实录提供，重击和轻击各有自己的节奏。轻擦声取自收折时的操作杂音。每个动作标记只触发一个声音，切枪或攻击打断检视后，后续扣合声不会提前响起。

## 原始录音

四个 Freesound 作品页均标明 [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/)，允许修改、商用和再分发。下表同时列出作者的原作页面与本次实际取样的公开播放器音频。仓库只包含裁切、混音后的短片段。

| 代号 | 作者与原作 | 录制方式 | 取样版本 |
| --- | --- | --- | --- |
| S | 170129 · [opening and closing switchblade.wav](https://freesound.org/people/170129/sounds/408259/) | Zoom H6 录制弹簧刀开合，原录音 48 kHz、24 位 | [公开 MP3](https://cdn.freesound.org/previews/408/408259_7906405-hq.mp3) |
| K | SyntaxSeed · [Pocket-Knife.flac](https://freesound.org/people/SyntaxSeed/sounds/244772/) | 近距离录制折刀与钢制刀柄的开合，作者用 Audacity 降噪 | [公开 MP3](https://cdn.freesound.org/previews/244/244772_4465058-hq.mp3) |
| W | qubodup · [Swoosh Metal Rod Swing Sound made with Bamboo Stick](https://freesound.org/people/qubodup/sounds/60006/) | Zoom H2 录制竹棒掠过的风声 | [公开 MP3](https://cdn.freesound.org/previews/60/60006_71257-hq.mp3) |
| B | qubodup · [Swosh Sword Swing](https://freesound.org/people/qubodup/sounds/59992/) | Zoom H2 录制另一段较低沉的竹棒挥动声 | [公开 MP3](https://cdn.freesound.org/previews/59/59992_71257-hq.mp3) |

## 动作与剪辑

文件位于 `assets/foley/knife-*.pcm`，下表列出星号对应的文件名。时间是各录音在公开 MP3 中的取样中心，单位为秒。

| 事件 | 动作 | 文件名 | 时长（毫秒） | 取样 |
| --- | --- | --- | ---: | --- |
| 1 | 出刀 | draw | 120 | K 47.594，W 0.093 |
| 2 | 转轴轻响 | pivot | 42 | S 9.175 |
| 3 | 锁扣到位 | latch | 58 | K 30.456 |
| 4 | 轻击 | cut | 160 | W 0.093 |
| 5 | 重击 | chop | 310 | B 0.106，W 0.093 |
| 6 | 刀柄回弹 | bounce | 63 | S 17.928 |
| 7 | 刀柄掠过 | pass | 85 | W 0.093，S 11.769 |
| 8 | 刀柄反向掠过 | return | 74 | W 0.093 倒放，K 7.758 |
| 9 | 掌中接柄 | catch | 55 | K 3.740，S 45.650 |
| 10 | 指环旋转 | spin | 198 | W 0.093，K 47.594 |
| 11 | 指环停转 | stop | 48 | S 11.769 |
| 12 | 重刃挥动 | sweep | 235 | B 0.106，W 0.093 |
| 13 | 折刀扣合 | snap | 66 | K 37.785 |
| 14 | 手部轻擦 | rustle | 116 | S 45.650，W 0.093 |

用 FFmpeg 解码并混成 24 kHz 单声道。剪辑时调整片段播放速度、滤除低频杂声，给挥动声加淡入淡出，在金属瞬态上做轻度软限幅。全部声源均来自上表录音。成品为无文件头的小端有符号 16 位 PCM，共 78,240 字节。游戏由 `src/music/steel.rs` 原速播放，各事件首尾采样均为零，增益上限为 0.54。
