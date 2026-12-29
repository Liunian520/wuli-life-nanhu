# 南湖排行榜联调

此目录提供可独立运行的本地游客榜，用来核对客户端行为和服务端约束。它不会变更生产数据、发放线上游客凭据或发布游戏。

## 本地运行

可在仓库根目录执行 `python server/play_local.py` 一次启动标准版与本地测试服务。

也可在仓库根目录执行 `python server/leaderboard.py`，本机服务监听 `127.0.0.1:19792`。网页客户端使用 [本地测试榜](http://127.0.0.1:19792/)，需先构建发行版 wasm。Windows 客户端以 `nanhu.exe --local-board` 或 `nanhu-pro.exe --local-board` 启动。标题显示“本地测试榜”即为本地环境。默认启动使用线上设备登记与云榜服务，测试库与线上完全分开。

按 B 打开榜单，点顶部榜名切换。选择「修改昵称」，输入后选择「确认保存」。Windows 编辑时启用中文输入法，支持 Ctrl+V，Esc 取消。选词时的回车、退格和 Esc 由输入法处理。保存成功后立即更新两榜上的既有记录。服务器以北京时间计算下月同日同一时刻，没有对应日期时取月底。改成原名或被拒绝不消耗次数。两个榜单共用一个冷却时间。

Windows 标准版和 Pro 使用同一 Windows 用户目录内的随机游客凭据，保存在 `%LOCALAPPDATA%\Nanhu\leaderboard\device.v1`，本地测试改用 `leaderboard-test`。浏览器用当前站点 localStorage。清除凭据会更换游客身份。浏览器与桌面、不同系统用户和不同浏览器配置不共享凭据。不会读取硬件序列号。凭据不能出现在榜单、日志、安装包中。服务器只持久化其摘要。存储不可用时仅浏览。

本地库位于 `output/nanhu-board.sqlite3`。服务只接受游客，请勿向公网暴露。测试命令为 `python -m unittest discover -s server`、`node tools/test_leaderboard.cjs` 和 `cargo test --locked --release leaderboard`。

## 南湖线上协议（1.3.6）

标准版和 Pro 共用同一个应用的两张排行榜，平台为 Windows，版本号为 1.3.6，版本码为 1360。浏览器使用标准版包名。正式接口根地址为 `https://app.liunianai.cn/api/v1/app/leaderboards`，请求携带 X-App-Package、X-App-Version-Code、X-App-Version-Name、X-App-Channel，JSON 请求使用 application/json。响应正文以 ok 标识成功，结果在 data 中，失败时提供 code 和 message。

- 标准版包名为 `cn.liunianai.wulilife.nanhu`，Pro 包名为 `cn.liunianai.wulilife.nanhu.pro`。
- 游客首次打开榜单或直接开局时，客户端在本机生成并持久保存 32 字节随机凭据。向 `POST /device-session` 发送空 JSON 对象，X-LB-Device-Key 为 64 位小写十六进制凭据。服务器只保存摘要与随机主体的映射，返回 guest_token、expires_at 和 expires_in。有效期一小时，客户端提前一分钟续签，重启时用同一凭据换取新票据。
- 只有登记接口接收 X-LB-Device-Key。其他需身份的请求只携带短期 X-LB-Guest-Token。两版均按本机设备凭据登记，排行榜不再随账号或授权状态切换身份。不得在日志、公开页面或 ZIP 中暴露任何凭据。普通游客登记不需要人机验证，其他应用原有 guest-session 不变。
- 下表中 `{board}` 为 `invasion_score` 或 `campus_trial`。两榜按主体保留最佳成绩。对局的 edition 仅用于标明成绩来源。改名、开局、提交和查询我的成绩共用设备身份。

| 请求 | 作用 |
| --- | --- |
| GET /{board}?partition=default&period=current&min_trust=guest&limit=10 | 含游客的公开榜单，返回 entries 和 total |
| GET /{board}/me | 当前主体的 display_name、next_change_at、rank、is_public_listed、my_entry、total |
| POST /{board}/runs | 用 partition_key=default 领取一次性 run_uid |
| POST /{board}/submit | 用同一主体提交 run_uid、idempotency_key（同 run_uid）、partition_key、score_value、duration_ms 和 metadata。按榜单保留最高分或最短毫秒数 |
| POST /{board}/profile | 发送唯一业务字段 display_name。返回 display_name 和 next_change_at |

改名限制为 2 至 12 个汉字、英文字母或数字。服务器使用内容词表和现有审核规则，拒绝不合规昵称（422），封禁期间不能改名（403）。服务端事务锁定同一主体的档案，两榜共用冷却时间。按北京时间计算至下月同日同一时刻，无对应日期取月末。未到期返回 429 和 errors.next_change_at。重复提交原名不再计次。更新昵称同时修改已上榜条目，清理榜单缓存。成绩请求不能修改昵称。

两张榜均向游客公开。取消新游客前 50 名自动隐藏，保留每个游客每榜每小时最多五次提交、IP 限频、封禁、成绩区间、服务器计时、异常成绩人工复核和一次性开局回执。异常成绩可能进入 pending，客户端不应把未公开的成绩显示为已公开。

游客凭据按 Windows 用户或浏览器站点数据保存，不采集硬件序列号。清空该凭据会建立新游客身份。浏览器、不同 Windows 用户与不同浏览器配置不能自动互认。

## 历史记录合并

本地 SQLite 服务提供离线函数 `merge_verified_device(path, device, legacy)`。仅在服务端有可信证据证明旧主体专属于同一个设备时使用。参数是库中已验证的设备主体和旧主体，不传原始凭据。函数在同一事务内按战斗最高分、竞速最短用时保留整条记录，同分保留最早达成者。旧主体后续请求指向同一设备，昵称按最近改名时间保留。本地 HTTP 接口不接受任何绑定参数。

生产平台需在服务端按已验证的设备关联处理历史成绩并刷新排名缓存。共有账号或曾跨设备的授权需逐局核对来源。公开榜单不提供设备关联，禁止凭昵称或 IP 自动合并。
