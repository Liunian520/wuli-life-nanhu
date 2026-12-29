# 项目协作协议（武理人生-南湖 / 开源版 & Pro 畅玩版）

本文件固化项目的发行边界、版本隔离与授权安全规则，所有协作者与 AI Agent 在修改代码、打包或发版前均须严格遵守。

## 1. 开源版与 Pro 版的唯一差异边界

- **开源标准版（MIT）**：包含武汉理工大学南湖校区 3D 漫游、观光模式、日常模式、奶蛙入侵模式、载具、校园活动与公共更新器。
- **Pro 畅玩版（闭源专有，不开源）**：**唯一区别**是在日常模式基础上新增 **「畅玩模式」**（包含奶蛙模式全套热武器，移除奶蛙/小奶蛙/同化同学，更高自由度与破坏力），并需通过 **Liunian License Engine 卡密授权** 解锁。
- **严禁泄密**：Pro 专有源码、卡密授权客户端、打包/发版脚本、私钥与授权配置一律存放在根目录 `pro/` 下。`pro/` 已写入 `.gitignore` 和 `.github/workflows/check.yml` 阻断名单，**严禁提交到开源仓库**。
- **零 CI 污染**：不得为了 Pro 版改动 `Cargo.toml` 依赖或 `Cargo.lock`，保证开源克隆、`--locked` CI 检查与 `wasm32-unknown-unknown` 网页版构建零变化。Pro 代码仅在本地满足 `NANHU_PRO=1` 且存在 `pro/mod.rs` 且非 `wasm32` 时由 `build.rs` 条件注入（`cfg(pro_edition)`）。

## 2. 同步更新与发版铁律（含双端改动自动识别）

- **自动识别：双端同步更新 vs 仅 Pro 单独优化**：每次接到开发、优化或修复需求时，先按下列矩阵自动归类改动范围，再决定修改位置与发版动作：

| 改动类型 | 涉及范围 | 是否同步开源版 | 发版要求 |
| --- | --- | --- | --- |
| **双端同步更新（公共核心）** | 校园场景/建筑/地标/道路、人物与载具、观光/日常模式玩法与 UI、**奶蛙入侵模式（模型/贴图/小奶蛙/同化同学/Boss 平衡与数值/热武器与开镜持枪底层系统）**、渲染性能/加载页、公共更新器核心逻辑 | **是**（直接改 `src/` 公共代码） | 必须基于同一版本代码**同步编译并发布标准版 + Pro 版**，保持除「畅玩模式 + 卡密授权」外 100% 一致 |
| **仅 Pro 单独优化（闭源专有）** | **畅玩模式**专属规则/HUD/重生保枪/一键修复、**Liunian License Engine** 卡密授权引擎与激活界面、`pro/config.rs` 公钥轮换、`pro/` 打包发布脚本 | **否**（仅改 `pro/` 或 `#[cfg(pro_edition)]` 挂钩，绝不改变开源版行为） | 仅需重新编译并发布 **Pro 版**（`cn.liunianai.wulilife.nanhu.pro`），不得污染开源仓库或 `Cargo.toml` / `Cargo.lock` |
| **混合需求** | 单次需求同时包含公共核心与 Pro 专有改动 | 公共部分同步开源，专有部分留在 `pro/` | 先完成公共改动并通过开源桌面 + `wasm32` CI，再合入 Pro 专有改动；因含公共改动，**发版时必须双端同步发布** |

- **每次开源版更新必须同步更新 Pro 版**：凡属「双端同步更新」或「混合需求」的提交，发版时必须同时基于同一版本代码重新编译并发布标准版与 Pro 畅玩版，保持两端除「畅玩模式 + 卡密授权」外 100% 同步一致。
- **双端包名与产物严格隔离（严防误覆盖）**：

| 项目 | 开源标准版 | Pro 畅玩版 |
| --- | --- | --- |
| 应用 `slug` | `wuli-life-nanhu` | `wuli-life-nanhu` |
| 更新通道 `package_name` | `cn.liunianai.wulilife.nanhu` | `cn.liunianai.wulilife.nanhu.pro` |
| 可执行文件名 | `nanhu.exe` | `nanhu-pro.exe` |
| 安装包身份标识 `edition.txt` | `standard` | `pro` |
| 更新缓存目录 | `%LOCALAPPDATA%\Nanhu\updates` | `%LOCALAPPDATA%\NanhuPro\updates` |
| 安装包文件前缀 | `wuli-life-nanhu-v` | `wuli-life-nanhu-pro-v` |

- **自更新互斥校验铁律**：`apply-update.ps1` 解压后必须校验目标包内存在对应版本的 exe（`$ExpectedExe`）、**不存在**另一版本的 exe，且若存在 `edition.txt` 必须与 `$ExpectedEdition` 完全一致。任何不匹配必须立即终止替换并弹窗告警，**绝不允许开源版覆盖 Pro 版，也不允许 Pro 版覆盖开源版**。
- **上传前二次校验**：发版脚本必须读取 ZIP 内 `edition.txt` 与 exe 文件名并与目标 `package_name` 一一对应后才允许上传。

## 3. 卡密授权安全规范（Liunian License Engine）

规范文档：`https://app.liunianai.cn/docs/agent/license.md`

1. **零管理凭证**：客户端二进制、开源仓库与前端代码中严禁出现 `AGENT_TOKEN`、`/api/v1/agent/licenses/*` 调用，或明文 `license_key` 日志与明文落盘。
2. **禁止裸 `if (licensed)` 开关**：畅玩模式关键数值与解锁参数须由服务端 X25519 `sealed_payload` 下发并在内存解封后驱动。
3. **严格密码学契约**：
   - `lnlic1.<b64url_payload>.<b64url_sig>` 的 Ed25519 验签输入是 **`base64url_decode(parts[1])`**（不含 `lnlic1.` 前缀），且须支持 `signing_kid` / `previous_signing_kid` 密钥轮换。
   - DPoP 证明原文严格 6 行 `\n` 分隔且无尾换行，并校验 `claims.dpk == sha256_hex(raw_dpop_pubkey)`。
   - 本地租约状态须经 Windows DPAPI + 设备绑定 HMAC-SHA256 保护并原子写入，配合单调时钟 + HWM 高水位防时间回拨。
4. **严格 Fail-Closed**：验签失败、过期、吊销、设备/指纹不匹配或检测到时间回拨时，立即清除本地租约并阻断畅玩模式，绝不降级放行。

## 4. 开发与验证基线

开源标准版提交/发版前须通过：
- `cargo fmt --all -- --check`
- `node tools/test_controls.cjs`
- `python tools/font.py --check`
- `cargo clippy --locked --release --all-targets -- -D warnings`
- `cargo test --locked --release`
- `cargo build --locked --release`
- `cargo clippy --locked --release --target wasm32-unknown-unknown -- -D warnings`
- `cargo build --locked --release --target wasm32-unknown-unknown`

Pro 畅玩版私有构建须额外运行 `NANHU_PRO=1` 的 clippy/test 与 `pro/build_pro.ps1`，详见本地私有文档 `pro/PRO_PROTOCOL.md`。

## 5. 网页版独立适配与上线

- 网页版是独立交付目标。今后每次网页版更新，包括影响 wasm32 的公共核心改动，验收后都必须部署到 https://app.liunianai.cn/nanhu/ 。仅完成本地编译、压缩包或仓库提交不能算上线。若当次用户明确要求不发布或部署受阻，须说明线上仍为旧版及待办。
- https://app.liunianai.cn/apps/wuli-life-nanhu 的「在线游玩」必须直接进入当次发布的 `/nanhu/<版本标识>/`，与原有下载按钮并存。仅对该应用展示，保留站点首页、其他应用与下载渠道。
- CDN 可能忽略查询参数。每次使用打包脚本输出的内容标识作为新目录名，禁止复用旧目录。同步更新下载页按钮、站点前端构建与 `/nanhu/` 默认入口，保留历史版本目录。不能只改 `?v=`。以公网实际加载的主页面、脚本、样式、WASM 和奶蛙独立资源包 `raid.bin` 的 SHA-256 与构建清单一致为准。
- 仅涉及 Web 的浏览器输入、布局、加载及 wasm32 专用显示适配，单独发布网页版。公共玩法和渲染变更仍按第 2 节执行桌面双版本同步。网页版只允许标准版公开构建，禁止包含 Pro、授权材料、本地专用素材或私密配置。
- 触屏必须独立适配。优先申请原生横屏，受限时强制横置画面与控件并同步换算触点。覆盖安全区、菜单点选、移动与转向并发、暂停和失焦释放，保留桌面浏览器键鼠操作。新增功能要检查是否有可用的触控入口与说明。奶蛙模式需另测多指移动与攻击、开关镜、换弹、切换武器和资源失败重试。
- 完成第 4 节检查，并在隔离浏览器中验证竖屏、横屏、小屏、桌面和 WebGL 实际运行。用 `python tools/build_public_web.py` 生成干净的公开站点包及校验清单。静态资源使用内容版本号。先上传新版本目录并核对校验和，再原子切换，保留上版以便回滚。
- 上线后从正式下载页点击进入，检查页面、脚本、样式、WASM 类型与版本、标题页及漫游操作。记录线上地址、版本标识、实测结果和未验证项，不能把模拟器测试写成真机测试。

- 公开包保留原文件作为回退。同步上传带内容散列的压缩分块与 delivery.js，核对分块和解压后文件的 SHA-256。验证菜单后台预加载、二次进入大文件零请求、缓存损坏恢复、限流与恢复。运行 `node tools/test_delivery.cjs <版本标识>`（需要 Playwright）和 `php server/test_nanhu_session.php`（仅 CLI，隔离临时目录）。
- 游戏模拟、渲染、资源解压与缓存校验留在玩家设备。正式站点的名额接口单独部署 `server/nanhu-session.php` 到站点 public 目录，禁止 CDN 缓存。名额数据在站点根目录下的 `storage/app/nanhu-web`，仅 PHP 服务用户可读写。不得将测试脚本、名额数据打入网站包。调整容量须复核主机负载与保留余量。

### 网页固定入口与缓存

- `/nanhu/` 和 `/nanhu/index.html` 使用 `server/nanhu-entry.html`，`/nanhu/play.html` 指向同一文件。入口只负责查当前版本。禁止把某次发布的 HTML、版本号或固定版本的 base 地址写入入口。
- 保留 `/nanhu/current-v1.js` 和旧入口下的 `mq_js_bundle.js`、`controls.js` 兼容链接，均使用 `server/current-v1.js`。仅对固定入口导航生效，版本目录内部的游戏脚本与资源保持原样。部署时在新的 entry 目录单独安装启动脚本和入口，再原子切换目录。不能遗漏普通文件或覆盖历史版本文件。
- 先校验新版本资源和版本目录可达，再将 16 位小写十六进制构建标识写入站点 `storage/app/nanhu-web/current` 的同目录临时文件，以 PHP 运行用户为所有者、权限 0600，原子替换。回滚也要同步还原该标识与下载页链接。名额接口的 version 操作和首次 join 校验必须通过 POST 回源并返回 no-store，不得给正在游玩的用户强制切换版本。
- 上线前运行 `node tools/test_web_entry.cjs` 和已有交付测试。上线后分别用全新配置验证短网址、固定入口、下载页，并从已加载新版的浏览器重开旧书签。若旧入口及旧脚本仍同时命中早期 CDN 缓存，需在 EdgeOne 定向刷新这些地址。不得将回访成功视为首次访问成功。
