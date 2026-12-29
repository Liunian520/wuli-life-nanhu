# 创意工坊 · 活动协议 v1

主菜单点 **创意工坊** 或按 **7**。顶部按钮或数字键 **7** 可在观赏和日常模式之间切换。选择作品后点「开始活动」或按回车。按 Esc 返回主菜单。

已在日常或观赏模式中时，进入 **F2 校园手册 → 7 创意工坊**。用上下键选择作品，回车开始。触屏点「手册」「创意工坊」，点左侧作品和「开始活动」。按路线依次完成各站。地图和手册打开期间活动暂停。重新打开手册可继续或结束，切换作品会结束旧活动。开始其他引导、快速传送或重开会中止原路线。完成标记只留在本轮，不计入排行榜或永久徽章。

![创意工坊界面](../docs/workshop.png)

## 第一次投稿

委托 Agent 投稿时，先[复制投稿自审契约](../docs/AGENT_CONTRACT.md)，再补充作品 ID、公开署名和玩法目标。请把作品数据与新增引擎能力分开提交。只改活动时无需调整游戏版本或附带安装包。

作品通过 GitHub Pull Request 投稿，仓库所有者审核后随统一版本内置。没有后台订阅、自动下载或本地插件执行。只想提想法时可以直接[开工坊提案](https://github.com/Liunian520/wuli-life-nanhu/issues/new?template=workshop.yml)。

1. 按[贡献指南](../CONTRIBUTING.md) Fork 并配置 upstream，安装稳定版 Rust、Python 3.10+ 和 fontTools。下例把 River 和 river 换成个人 GitHub 公开账号及其小写形式。
2. 用脚手架新建一个文件。只要独立文件，无需登记索引、修改 Rust 或提交编译结果。

```sh
git fetch upstream main
git switch -c workshop/lake-walk --no-track upstream/main
python tools/workshop.py new River lake-walk
```

3. 编辑 `workshop/packs/river.lake-walk.json`。先参考[广场慢走](packs/liunian520.campus.json)和[骑行接力](packs/liunian520.ride.json)。可将编辑器的 JSON Schema 关联到 [schema-v1.json](schema-v1.json)。不要在文件内额外加入 $schema 字段。
4. 构建并试玩。检查第二站不能提前完成，离开停留范围会重新计时，开始其他活动后旧路线不再计分。找一位同伴试着按说明独立完成。如果不具备某端的设备，请在 PR 写明。

```sh
python tools/workshop.py check --base upstream/main
python tools/font.py --check
cargo run --locked --release
git add -- workshop/packs/river.lake-walk.json
git diff --cached --check
git diff --cached
git commit -m "添加湖畔步行活动"
git fetch upstream main
git diff --name-status upstream/main...HEAD
git diff --check upstream/main...HEAD
```

5. 按[提交前检查](../CONTRIBUTING.md#提交前检查)核对最新主线和全部待推送提交。确认后运行 `git push -u origin workshop/lake-walk`，向主仓库 main 发起 PR。在说明中填写作者、ID、版本、玩法与实测平台。缺字时先用现有字形，或提议由维护者统一更新字库。只提交自己有权按 MIT 发布的原创文本与活动数据。不得冒用他人账号、附带私人资料、上传第三方模型或重发其他作者的作品。协作者在 PR 中公开确认署名，合并时保留实际作者。原创贡献的版权仍归各自作者，按[项目许可](../LICENSE)授权。游戏自带第三方素材的许可不因此改变。

## 文件契约

每个文件是 UTF-8 无 BOM 的 JSON 对象，上限 8192 字节。目录仅接受普通文件，最多 64 件，按文件名排序。禁用重复键、注释、未知字段、路径引用和可执行扩展。数值均使用十进制整数。文件名为 `<id>.json`。所有字段必填，构建校验包含 Schema 以外的跨字段约束。

| 字段 | 规则 |
| --- | --- |
| api | 整数 1，代表宿主协议，与游戏版本、作品版本分别管理 |
| id | 小写账号 + 一个英文点 + 作品名。两段分别最多 39 和 32 个字符，只允许小写英文字母、数字、段内单个短横线 |
| author | GitHub 公开账号，忽略大小写后与 ID 第一段相同。身份和共同署名由维护者复核 |
| version | X.Y.Z 三段，每段 0 至 65535，无前导零，不用 0.0.0。更新已有内容须递增 |
| license | 固定为 MIT，适用于本次原创贡献 |
| title / summary | 1 至 12 / 1 至 22 个字符，不能有首尾空格。支持可打印 ASCII、U+4E00 至 U+9FFF 以及「。，！？、·」中的标点，字体必须覆盖 |
| limit | 0 表示不限时，或 10 至 3600 秒。必须大于总停留秒数，并留出实际移动时间 |
| steps | 按序完成的 1 至 12 个站点。相邻站点不能相同 |

每站只允许 `place`、`travel` 和 `hold`。以下片段表示骑行到厚德广场，再步行到图书馆并停留 2 秒。

```json
[
  {"place":"houde", "travel":"ride", "hold":0},
  {"place":"library", "travel":"walk", "hold":2}
]
```

| place | 游戏地标 | place | 游戏地标 |
| --- | --- | --- | --- |
| boxue | 博学广场 | main | 博学主楼 |
| houde | 厚德广场 | library | 南湖图书馆 |
| stadium | 南湖体育场 | zhuoyue | 卓越门 |
| xiongchu | 雄楚门 | | |

- `travel` 为 any（任意）、walk（步行）或 ride（骑行）。条件针对到站与停留期间，途中可以换交通方式。汽车只满足 any。鸟瞰和上下车动作不计。
- `hold` 为 0 至 30 秒。到站判定使用游戏地标中心，水平距离小于 4.5 游戏米且离地高差不超过 1.6 米。连续满足条件才能累计停留时间，离开或切换为不符的交通方式会清零。0 表示到达即通过。
- 每次模拟更新最多过一站。使用游戏模拟时间，超过 limit 即结束。在 0 秒剩余的边界仍可完成最后一站。没有联网计分或后台计时。
- 相同作品的不同版本沿用 ID。修正文案递增 Z，兼容扩展递增 Y，重做规则递增 X。全新玩法使用新 ID。作者更名、下架或权属争议请先提交提案，不在他人名下创建替代作品。

## 开发者扩展边界

| 模块 | 责任 |
| --- | --- |
| [构建编译器](../src/workshop/compiler.rs) | 解析、校验、排序和生成静态目录。出错阻断构建，报出文件名，不跳过坏包 |
| [运行状态](../src/workshop.rs) | 只维护当前作品、站序、停留、倒计时与本轮完成集合。单次更新只处理当前站 |
| 游戏适配 | 宿主将移动和位置转换成到站条件，由宿主控制导航、结束、重开及消息。数据包拿不到游戏对象 |
| [选择界面](../src/journal/board/workshop_tab.rs) | 手册内分页展示。作品超过四站时，可点路线或用左右键翻看 |
| 发布 | Windows 与 Web 编译同一目录。网页资源按版本整体发布，旧标签页保持自己的目录 |

活动数据不具备读取存档、联网、访问文件系统、执行脚本、申请权限、写入排行榜或修改其他模块的接口。构建时使用 Rust 的 JSON 解析依赖，运行时使用只读静态数据。对含源码或构建脚本修改的 PR，先审查差异，再在隔离环境构建。

### 新协议提案

有新机制时先用工坊 Issue 描述目标与最小示例，包括输入事件、可产生的结果、状态的所有者、资源上限、异常处理、暂停与取消、键鼠触屏、测试和旧作品兼容策略。单纯投稿无需先开 Issue。

保持 API 1 的字段含义、地标标识和时间语义稳定。新能力通过维护者评审后在宿主增加有限接口。需要破坏性修改时引入新的 API 版本，提供旧样例回归、迁移说明、并行读取期和停用公告，避免静默改变老作品。将来如支持存档，应按作品 ID 和数据版本隔离并提供迁移与卸载方案，不能以目录序号作为存档键。如提议在线分发或脚本引擎，须另行评估内容审核、签名、撤回、资源配额、隔离与隐私，当前版本不提供这些能力。
