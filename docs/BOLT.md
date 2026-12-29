# 第一人称枪械机械声

`assets/foley/bolt-*.pcm` 共五段。全部为 **24,000 Hz、单声道、16 位有符号小端整数、无文件头**。表中时间从各文件开头起算。若要把动作卡在金属撞击上，可按主峰时间提前触发。

| 文件 | 动作 | 时长 | 主峰 | 声音层次 |
| --- | --- | ---: | ---: | --- |
| `bolt-open.pcm` | 开栓 | 350 ms | 141 ms | 轻响、后拉、撞停，194 ms 处叠入短促的弹壳声 |
| `bolt-close.pcm` | 闭栓 | 245 ms | 122 ms | 滑动后落锁，保留较低沉的撞击尾音 |
| `bolt-mag-out.pcm` | 拆弹匣 | 180 ms | 11 ms | 先响卡扣，再听到抽离和衣料摩擦 |
| `bolt-mag-in.pcm` | 装弹匣 | 224 ms | 98 ms | 轻触、推入，再扣紧 |
| `bolt-draw.pcm` | 切出枪械 | 216 ms | 123 ms | 用衣料摩擦和枪机轻响表现抬枪就位 |

## 实录来源和许可

下列五项在 Freesound 的作品页均标明 [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/)，允许修改、商用和再分发。剪辑使用播放器公开提供的高质量 MP3 预览。仓库只收录剪辑后的 PCM。各动作的声音由实录片段组合，不对应某款枪的完整操作录音。

| 代号 | 录音作者和作品页 | 采用内容 |
| --- | --- | --- |
| K | AugustSandberg · [Bolt Action Rifle Reload](https://freesound.org/people/AugustSandberg/sounds/508747/) | 作者在室内用 Sony PCM M-10 录制的枪机动作 |
| C | kmmediafactory · [Bullet Shell.mp3](https://freesound.org/people/kmmediafactory/sounds/580287/) | 弹壳落地的短促金属声，用作开栓尾音 |
| O | brianhanson2nd · [Magazine Removal](https://freesound.org/people/brianhanson2nd/sounds/171208/) | 取出弹匣 |
| I | brianhanson2nd · [Magazine Insert](https://freesound.org/people/brianhanson2nd/sounds/171209/) | 装入弹匣 |
| F | xkeril · [Clothes movements (walking foley)](https://freesound.org/people/xkeril/sounds/788342/) | 衣物活动时的摩擦声 |

## 剪辑记录

用 FFmpeg 解码预览并下混为 24 kHz 单声道浮点音频。按下表截取素材，滤掉低频底噪，适当加强约 240 Hz 的撞击感和 3.45 kHz 的金属细节。变速时音高跟随变化。每层按自身峰值调整音量后错开叠加，混合后做软限幅、0.7 ms 淡入和 20 ms 淡出。最终峰值归一到 0.95，四舍五入转成 i16，首尾采样均为零。

每段依次列出素材代号、原预览起止毫秒、播放倍率、相对峰值和在成品中的起点。预览时间以解码后的第一帧为零。

| 动作 | 片段 | 倍速 | 峰值 | 起点 |
| --- | --- | ---: | ---: | ---: |
| 开栓 | K 20081–20317 | 0.90 | 0 dB | 0 ms |
| | K 3087–3170 | 0.81 | −4 dB | 0 ms |
| | C 6264–6422 | 0.99 | −13 dB | 194 ms |
| 闭栓 | K 3457–3655 | 0.88 | −1 dB | 0 ms |
| | K 8283–8357 | 0.91 | −10 dB | 1 ms |
| | K 20471–20615 | 0.82 | 0 dB | 63 ms |
| 拆弹匣 | O 518–681 | 0.92 | 0 dB | 0 ms |
| | K 11047–11209 | 1.00 | −8 dB | 0 ms |
| | F 779–943 | 1.03 | −20 dB | 17 ms |
| 装弹匣 | I 1072–1186 | 0.92 | −6 dB | 0 ms |
| | F 1322–1494 | 1.00 | −19 dB | 0 ms |
| | I 1212–1365 | 0.91 | 0 dB | 66 ms |
| 切出 | F 2429–2641 | 1.00 | −14 dB | 0 ms |
| | K 15088–15265 | 0.96 | 0 dB | 10 ms |
