# 渲染迭代记录

## 2026-12-17：鸟瞰省去空的动态阴影通道

- 引擎：Macroquad 0.4.16。原实现即使没有人物、车辆或玩家模型，也每帧切往 1024 × 1024 的动态阴影缓冲并清屏。鸟瞰现在不提交这个通道，主着色器也不读取上一帧的动态阴影纹理；静态建筑阴影、玩家附近原有地面暗化、地面视角的动态阴影均保留。
- Windows：用 \`--preview\` 在独立目录运行新旧版本。九张截图中八张逐像素相同，包含两张鸟瞰和切回地面的步行图；地图有 28 个像素不同，同一二进制重复截取地图也不完全一致。
- Web：WASM Release 构建通过；本地 Edge 加载页面并测试 B 键，未出现浏览器控制台错误。7 项 Rust 测试、浏览器控制逻辑测试及 Clippy 均通过。
- 已验证的是鸟瞰每帧少一个离屏通道。尚未测量 GPU 帧时间，不据此声称帧率提升。

## 下一轮

1. 建立固定相机路径和帧时间基线：博学广场步行、南门驾车、全校鸟瞰；分别记录 Windows / Web 的帧时间中位数与 P95，剔除启动和截图读回。
2. 再决定画质选项：若浏览器高 DPI 受填充率限制，先测动态分辨率或阴影档位；若受提交限制，统计各视角可见网格与批次，再调整 32 米分块，避免无数据重做 LOD。
3. 体验与细节：在地图、鸟瞰切回地面及窄路驾车三段验证焦点、镜头碰撞与导航提示；场景先补一条从入口到博学广场的代表性步行路线，按 SURVEY.md 区分已核实与示意细节。

参考：[Macroquad 0.4.16 相机 API](https://docs.rs/macroquad/0.4.16/macroquad/camera/fn.set_camera.html)、[WebGL 性能实践](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API/WebGL_best_practices)。

## 2026-12-17：固定视角帧时间基线

独立 Cargo 功能 `frame-benchmark`：博学广场步行视角、卓越门驾车视角、全校鸟瞰。保留原地形、NPC 画面、导航和 HUD，固定机位与动画时刻，不读取玩家输入；每个场景预热 90 帧，再测 360 帧。实测帧缓冲 1280×720、DPI 1.00；原生配置保持 MSAA 4×，Web 沿用原 WebGL 配置。本轮每种配置采一次，不是移动路线、加载时间或多机器测试。

| 设置 | 步行，P50/P95（ms） | 驾车，P50/P95（ms） | 鸟瞰，P50/P95（ms） |
| --- | ---: | ---: | ---: |
| Windows 默认 VSync（请求 swap interval 1） | 5.556 / 5.804 | 5.552 / 5.868 | 5.555 / 5.916 |
| Windows 请求关闭 VSync（`--uncapped`） | 2.714 / 3.033 | 1.775 / 2.312 | 1.515 / 1.988 |
| Edge 前台 WebGL（浏览器控制帧节奏） | 6 / 6 | 6 / 6 | 6 / 6 |

`frame_ms` 从本帧处理前到下一帧恢复，包含队列、交换及等待；`prep_ms` 是应用侧、进入 `next_frame` 前的 CPU 经过时间（含其中的驱动调用）；`light_ms` 是其内部的 `Light::render` 区段（包括角色生成、阴影和可见场景提交），不是 GPU 耗时。未使用 GPU 时间戳，不能把解除限帧测得的时间当作实际显示 FPS，或从默认 VSync 的相近结果推断渲染成本相同。Web JS bundle 用 `Date.now()`，输出以约 1 ms 粒度取整；三个 6/6 不代表真实帧时间完全相同。Windows 解限帧时，步行的应用准备 P50 为 2.665 ms（驾车 1.716、鸟瞰 1.459），其中渲染区段为 2.215 ms（驾车 0.883、鸟瞰 0.672）。优先把步行区段细拆为角色网格生成、阴影、静态物件提交，再用一段真实的行走路线测抖动；现有数据不足以证明调低阴影画质有收益。

### 复测

- Windows：`cargo build --locked --release --features frame-benchmark --target-dir target/benchmark`。从空目录运行新建的 `target/benchmark/release/nanhu.exe` 绝对路径，等待自动结束，读取当前目录的 `nanhu-frame-benchmark.txt`。另开空目录可传 `--uncapped` 复测，系统和驱动仍可能覆盖这个请求。
- Web：`cargo build --locked --release --features frame-benchmark --target wasm32-unknown-unknown --target-dir target/bench-web`。把 `web` 的 HTML、JS 复制到独立临时目录，仅在该目录放入基准版 `nanhu.wasm`。用本地 HTTP 服务打开，页面保持前台、1280×720、缩放 100%，查浏览器控制台的三条 `NANHU_BENCH`。不要覆盖正式 Web 的 WASM。
- 检查依据：[Macroquad 计时源码](https://docs.rs/crate/macroquad/0.4.16/source/src/time.rs)、[浏览器绘制调度说明](https://developer.mozilla.org/en-US/docs/Web/API/Window/requestAnimationFrame)。

- 验证：8 项 Rust 测试（含统计计算）、Clippy、JS 输入测试、Windows 正常构建与 9 张预览截图、WASM 正常构建通过。没有更新正式 Web 二进制或发布包。独立 Web 基准首帧出现一次 `glBindTexture called with an already deleted texture ID`，时间在预热区内；之后三个场景都完成采样。普通 Web 页启动并按 B、M 时未见同类日志；该报错的具体来源尚未确认。

## 四档帧率验证

Windows 的 `frame-benchmark` 构建支持 `--caps`。在独立目录运行，固定博学广场步行视角、精细画质及 4× MSAA，依次测试 91、78、67、13 FPS。各档预热 90 帧、采样 360 帧，平均帧率按总帧数除以总时长统计，报告写入 `nanhu-frame-benchmark.txt`。此测量覆盖实际帧间隔，不代表复杂战斗或其他硬件的表现。

## 2026-12-27 全模式共享渲染与漫游回归

### 本轮改动

精细画质仍是默认选项，保留已有偏好。分辨率、角色几何细节、阴影尺寸和可见距离沿用原设置。

- 静态地图按 32 米分块，主视图按需上传顶点页，复用四边形索引。整页驻留不改变逐网格的视锥判断和提交顺序。需要腾出空间时先锁定当帧页，再回收最久未使用的页。超出预算的尾段沿用原绘制路径。CPU 仍保存全图几何，水面和后视镜仍走原来的绘制路径。
- 静态阴影每批提交 64 个网格，限制加载时框架保留的缓冲容量。动态角色的主视图和投影共用本帧上传的顶点。靠近视野边界时保留可能投影进画面的角色。镜面场景停用这一角色剔除。静态接触查询按 16 米格取候选，保留原有顺序。
- 新流水线创建失败时沿用原材质路径。网格布局、光照参数偏移、缓存分界、阴影边界和接触候选顺序都有回归测试。

### 同机实测

Windows，1280×720，DPI 1.00，精细画质。表中为帧间隔 P50 / P95，单位毫秒，越小越好。Windows 为解限帧、4× MSAA、每场景预热 90 帧再取 360 帧。Web 为无头 Edge、WebGL 1.0、ANGLE D3D11、RTX 5060 Laptop，预热 12 帧再取 60 帧。浏览器计时约 1 毫秒精度。各平台独立比较。

| 场景 | Windows 上轮基线 | Windows 本轮 | Web 原提交路径 | Web 本轮 |
| --- | ---: | ---: | ---: | ---: |
| 步行 | 10.80 / 12.75 | 2.57 / 2.88 | 14 / 25 | 6 / 6 |
| 驾车 | 22.32 / 27.90 | 1.59 / 1.98 | 58 / 62 | 6 / 6 |
| 鸟瞰 | 18.43 / 20.48 | 1.79 / 2.17 | 52 / 55 | 6 / 6 |
| 移动转向 | 10.53 / 14.75 | 2.05 / 2.70 | 29 / 41 | 8 / 10 |

Windows 基线取自保留的优化前基准。Web 对照取自本轮分批烘焙前的参考构建，已含前期 CPU 优化。表中 Web 数据取自下述 Node 脚本的连续三组运行。不同轮次有波动，例如另一次带绘制计数的 Web 测试步行 P50 为 8 毫秒。Windows 单独开启四档限帧，在步行机位平均为 91.01、78.00、67.00、13.00 FPS。

- Windows 四张同帧截图按表格顺序分别有 4、0、73、23 个 RGB 像素不同，最大单通道差 1/255。Web 直接读取帧缓冲，分别有 58、3、87、7 个 RGB 像素不同，最大单通道差 5/255。重复测试也有细微像素差异。每张共 921600 像素。
- Web 默认 128 MiB 地图顶点预算，首帧 73 页，四个场景后共 174 页、106100000 字节，采样点未触发回退。强制缩至 64 MiB 时，驾车及鸟瞰分别有 860、871 个尾段网格需要按原路径检查可见性。小缓存四张图对照最大单通道差 2/255。两种缓存均编译 22 个着色器、链接 11 个程序，未报告 GL 错误或上下文丢失。
- Web 基准结束时 WASM 线性内存由 601882624 降到 212664320 字节。该读数不含显存和浏览器其他进程。普通 Web 构建另外验证观赏模式、步行、地图、手册、暂停恢复、设置和窗口缩放，测试时拦截了云端更新请求。
- 此处测量预热后的脚本帧间隔，未覆盖首次跨区域加载的最慢帧、所有实际游戏模式、长时间运行、低显存设备、高 DPI 或其他浏览器。无法从这些数据推断任意硬件的稳定显示帧率。

### 复测方法

在独立输出目录构建，保持正式安装包和 Web 文件不变。Windows 运行前切换到空目录，以可执行文件的绝对路径传入 `--uncapped --capture --roam`，或单独传入 `--caps --roam`。

```powershell
cargo build --locked --release --features frame-benchmark --target-dir target/benchmark
```

Web 需要 Node 可加载开发工具 `playwright` 和本机 Edge。以下命令在新的 PowerShell 会话运行。当前参考开关仅关闭新提交路径，保留分批烘焙，因此重建的参考版本不复现旧的一次性烘焙内存占用。

```powershell
$env:NANHU_BENCH_SHORT = '1'
foreach ($kind in 'reference','normal','small') {
    $env:NANHU_BENCH_REFERENCE = $null
    $env:NANHU_BENCH_SMALL_CACHE = $null
    if ($kind -eq 'reference') { $env:NANHU_BENCH_REFERENCE = '1' }
    if ($kind -eq 'small') { $env:NANHU_BENCH_SMALL_CACHE = '1' }
    cargo build --locked --release --features frame-benchmark --target wasm32-unknown-unknown --target-dir target/bench-web
    if ($LASTEXITCODE) { throw 'Web benchmark build failed' }
    $dir = "output/roam-web/$kind"
    New-Item -ItemType Directory -Force $dir | Out-Null
    Copy-Item -LiteralPath web/index.html,web/controls.js,web/mq_js_bundle.js,target/bench-web/wasm32-unknown-unknown/release/nanhu.wasm -Destination $dir
}
$env:NANHU_BENCH_SHORT = $null
$env:NANHU_BENCH_SMALL_CACHE = $null
python -m http.server 19794 --bind 127.0.0.1 --directory output/roam-web
```

另开终端，运行下列命令保存每组的 `report.json` 和四张原始 PNG。比较时对齐同名截图，使用 RGB 数据，避免透明 HUD 被浏览器二次合成。

```powershell
foreach ($kind in 'reference','normal','small') {
    node tools/test_render_web.cjs "http://127.0.0.1:19794/$kind/" "output/roam-results/$kind" $kind
    if ($LASTEXITCODE) { throw 'WebGL regression' }
}
```

## 2026-12-27 地图回收长测

标准版后台基准按 360 帧一圈重复步行、骑行和鸟瞰，每段 120 帧，持续转向并跨过 32 米分块。分辨率为 1280×720，精细画质。独立运行时，去掉首圈后的 Windows 120 圈及 Web 60 圈帧间隔 P95 分别为 2.48 和 8 毫秒。按跨格当帧及前后各一帧统计，P95 分别为 2.30 和 7 毫秒。默认预算下首圈驻留 174 页，此后未继续增长。

- 强制 64 MiB 预算时，已释放的 WebGL 缓冲区编号在桥接层留下不断累积的空槽。现在只在缓冲区表内复用已删除编号。7 圈后编号表从原来的 2198 项降至 829 项，96 圈后仍为 829 项。更新 JS bundle 时请保留这一改动。运行 `node tools/test_webgl_buffers.cjs` 可复测 5000 次批量回收。
- 超出预算的可见尾段每 64 个网格提交一次。在相同小缓存基准中，结束时的 WASM 线性内存从约 288 MiB 降至 203 MiB。上节 Web 复测脚本会检查小缓存回退后的内存增长。
- 另做并发压力测试，Windows 460 圈和小缓存 Web 96 圈末圈各取 14 帧，与各自原提交路径对照，未发现整块缺失。并发时曾出现秒级停顿。独立 Windows 测试约第 28.5 秒也有一次慢帧，关闭新提交路径后仍能复现，原因未定。以上均为脚本渲染测试，未测真实前台输入、物理显存释放时刻或数小时连续运行。

## 基于 v1.8.2 的多视角渲染与水下缓存

雨天地面反射和骑行后视镜原本会让整幅地图每帧重新提交顶点。现在主画面、反射和后视镜共用静态地图缓冲，按各自的视锥选择可见部分，优先保留主视角。动态物体兼顾各视角和阴影范围。水下按相机所在的米级网格复用湖床几何，水面、气泡和角色照常更新。

普通四边形共用一份纹理坐标缓冲，博学楼窗格等特殊贴图保留独立坐标。全图顶点和纹理坐标从 146.3 MiB 降到 119.6 MiB，低于默认 128 MiB 预算。驾车、鸟瞰两个测试视角需要逐帧回退的网格数从 355、276 均降至 0。另测了 64 MiB 下的分批回退。

### 本机三轮交替测试

基线为 v1.8.2。两组使用相同测试场景，分辨率 1280×720，精细画质。表中单位为毫秒，每格为三轮帧间隔 P50 和 P95 各自的中位数，越小越好。Windows 后台不限帧，每场景预热 90 帧后采样 360 帧。Edge 无头 WebGL 1 使用 ANGLE D3D11 和 RTX 5060 Laptop GPU，每场景预热 12 帧后采样 60 帧，计时精度为毫秒。横线表示未纳入此次网页对照。

| 场景 | Windows 基线 | Windows 本轮 | Edge 基线 | Edge 本轮 |
| --- | --- | --- | --- | --- |
| 雨天步行 | 5.585 / 6.499 | 2.751 / 3.263 | 10 / 11 | 6 / 6 |
| 晴天第一人称骑行 | 3.254 / 4.019 | 2.293 / 2.923 | 6 / 7 | 6 / 6 |
| 雨天第一人称骑行 | 4.231 / 5.400 | 2.278 / 2.857 | 9 / 10 | 6 / 6 |
| 潜水 | 0.581 / 0.709 | 0.556 / 0.709 | 6 / 6 | 6 / 6 |
| 步行 | 2.517 / 3.039 | 2.541 / 3.023 | — | — |
| 驾车 | 3.099 / 4.122 | 2.643 / 3.358 | — | — |
| 鸟瞰 | 3.139 / 4.062 | 2.775 / 3.396 | — | — |
| 步行转向 | 2.175 / 2.862 | 2.167 / 2.792 | — | — |
| 奶蛙群战 | 3.197 / 4.139 | 3.286 / 4.299 | — | — |

晴天步行基本持平。奶蛙群战 P50 增加 0.089 毫秒，P95 增加 0.160 毫秒。Edge 四个反射及潜水场景结束时 WASM 线性内存从 255.9 MiB 降到 219.2 MiB，不含显存和浏览器其他内存。Windows 另对比天气、握把、摔车和潜水共 83 组画面，82 组像素完全相同，余下一组潜水画面有 13 个像素相差一个色阶。未覆盖手机真机、长时间游玩和不同显卡上的前台帧率。

### 增加反射与潜水基准

在独立 PowerShell 会话中，构建带 `frame-benchmark` 的程序前设置 `$env:NANHU_BENCH_MIRRORS = '1'`，Windows 运行时传入 `--uncapped`。Web 沿用上文短测设置，取目录名 `mirrors` 并一并复制 `web/touch.js`、`web/touch.css`、`web/delivery.js`。启动本地服务后执行以下命令。恢复常规场景前清除该编译环境变量并重新构建。

```powershell
node tools/test_render_web.cjs "http://127.0.0.1:19794/mirrors/" "output/roam-results/mirrors" mirrors
```
