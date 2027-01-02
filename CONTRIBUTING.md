# 一起完善武理人生-南湖

可以从[反馈入口](https://github.com/Liunian520/wuli-life-nanhu/issues/new/choose)开始。无需先写代码，提供一条能复现的路线也很有用。请先搜索是否已有相同问题，有新线索可以补充到已有讨论。

## 使用 Agent 协作

[一键复制投稿自审与交接契约](docs/AGENT_CONTRACT.md) · [仓库规则](AGENTS.md) · [PR 模板](.github/pull_request_template.md)

请把同一份契约交给投稿和接收的 Agent，另附任务或 PR 链接。投稿方负责说明改变了什么和如何验证。接收方负责检查最新主线与尚未发布的工作。外部贡献者无需接触维护者的本地文件或任何私有版本。

## 推送前核对完整历史

请使用完整克隆，在推送前执行 `python -I tools/check_public_history.py HEAD`，也可以在命令末尾列出准备发布的分支和标签。检查会沿所有父提交读取路径、原始文件和提交说明。命中时只显示对象短编号与规则类别。请在本地核实，避免把可疑内容贴进公开日志或讨论。

后续提交删除文件仍会留下旧版本。请从最新主线新建分支，仅移入核实过的改动并保留原始署名，不要把过期克隆的整条历史合回来。自动扫描不能识别所有秘密，推送后的 CI 也不能撤回已经公开的内容。

## 共创活动

从[创意工坊指南](workshop/README.md)开始。已有能力能表达的活动，直接提交一个 JSON 文件。希望新增宿主能力，请先开[工坊提案](https://github.com/Liunian520/wuli-life-nanhu/issues/new?template=workshop.yml)，说明为什么现有接口不够。内容 PR 和引擎 PR 分开评审。

- 新作使用个人 GitHub 账号作为命名空间。维护者复核 PR 作者、公开署名、合作者同意与素材来源。文件格式检查无法证明著作权。
- 更新旧作先和原作者协商、保留 ID 和署名、提高版本号。撤下作品需在 PR 写明原因和对现有玩家的影响，避免将旧 ID 分给其他人。
- 提交前运行 `python tools/workshop.py check --base upstream/main` 和字体检查。提供从手册开始的通关步骤，标注未验证平台。不要上传构建目录、原始素材、个人信息或存档。
- 合并时核对 Squash 后的作者。共同作者自愿提供公开 GitHub noreply 地址时，在提交末尾保留相应的 `Co-authored-by` 行。不要公开私人邮箱。合并与正式上架是两个步骤，以上架版本的更新说明为准。

## 反馈场景偏差

1. 用 M 打开地图，标出位置和观察方向。写明版本、出发地、经过的路口以及步行或骑行状态。
2. 描述差异。例如“从图书馆朝南，右侧第一个绿带开口应对着人行横道”，比“人行道不对”更容易核对。
3. 有条件时附游戏截图、观察日期或可公开的资料链接。请遮住人脸、车牌和学号，不要上传未获授权的全景原片或私人空间资料。

## 贡献代码

在 GitHub 点 **Fork**，将自己的仓库克隆到本地，替换下面的 YOUR-NAME。

```sh
git clone https://github.com/YOUR-NAME/wuli-life-nanhu.git
cd wuli-life-nanhu
git remote add upstream https://github.com/Liunian520/wuli-life-nanhu.git
git fetch upstream main
git switch -c fix/sidewalk-crossing --no-track upstream/main
git status -sb
git rev-parse upstream/main
git merge-base upstream/main HEAD
```

下文使用 `upstream` 表示主仓库、`origin` 表示自己的 Fork。直接在主仓库建分支时，两者都可用指向主仓库的 `origin`。先检查远端归属，不要贴出带凭据的 URL。已有工作目录请先运行 `git status -sb` 和 `git worktree list`，保留所有未提交工作。分支混有无关改动时，从最新主线另建干净工作树。

一次只解决一组相关问题。涉及地形和建筑时请同时核对画面、步行、车辆、导航与地图，说明哪些尺寸有依据，哪些是估算。新增中文文案时运行字体检查。缺字时可在 Windows 上运行 `python tools/font.py` 重新生成子集，该命令会将字形集合发送给字体服务。

### 提交前检查

遵循[体积与运行性能验收](docs/PERFORMANCE.md)。两端构建后执行 `python -I tools/check_performance.py --base upstream/main`，直接在主仓库开发时改用 `origin/main`。附上相同场景下的前后数据。

先列出本次新增行为以及改动可能影响的旧行为。下面是公开标准版的基础检查。涉及工坊时另运行 `python tools/workshop.py check --base upstream/main`。涉及文档时逐个检查相对链接、操作步骤和命令对应的文件。不要把文案修订当成游戏发版。

使用当前稳定版 Rust。网页输入测试需要 Node.js，离线字体检查需要 Python 和 fontTools。

```sh
rustup target add wasm32-unknown-unknown
python -m pip install fonttools==4.57.0
cargo fmt --all -- --check
cargo clippy --locked --release --all-targets -- -D warnings
cargo test --locked --release
cargo build --locked --release
cargo clippy --locked --release --target wasm32-unknown-unknown -- -D warnings
cargo build --locked --release --target wasm32-unknown-unknown
node tools/test_controls.cjs
node tools/test_leaderboard.cjs
python -m unittest discover -s server
python tools/font.py --check
```

### 检查候选提交

以下示例只暂存已经跟踪文件中选中的改动。新文件用 `git add -- 文件路径` 单独加入。每组命令完成后先看结果，发现异常先修正。

```sh
git status --short --untracked-files=all
git diff
git add -p
git diff --cached --name-status
git diff --cached --check
git diff --cached
```

确认暂存范围后再提交。检查这次 PR 相对共同祖先的改动，也检查主线单独新增的内容。三点比较只能说明一侧的变化。

```sh
git commit -m "调整过街线旁的路缘坡度"
git fetch upstream main
git rev-parse upstream/main HEAD
git merge-base upstream/main HEAD
git diff --name-status upstream/main...HEAD
git diff --name-status HEAD...upstream/main
git diff --check upstream/main...HEAD
git diff upstream/main...HEAD
git log --name-status upstream/main..HEAD
git status -sb
```

- 用 `git show 提交号` 检查每个待推送提交。查看二进制来源、文件元数据、提交邮箱、截图、日志和已删除文件。最终差异为空也可能有早期提交泄露隐私。发现不应公开的内容时停止推送，从干净主线重新挑选可公开改动。已公开的凭据应立即通知负责人撤销，删除分支无法保证清除历史。
- 若主线有新提交，先核对影响，在独立工作树验证合并结果。若工作区仍有改动，确认测试使用的内容确实都在候选提交中。不要通过复制整份旧工程、放宽检查或忽略失败测试来合并。
- 检查通过并获得推送授权后，本例运行 `git push -u origin fix/sidewalk-crossing`。向 `Liunian520/wuli-life-nanhu:main` 创建 PR，按模板写清复现和验证结果，注明未测平台。关联问题可写 `Closes #123`。

## 接收与合并

1. **固定比较对象。** 记录当前主线、PR 最新 HEAD 和共同祖先的完整 SHA。接收方另查本地未发布的相关改动，逐项标注“已在主线、已在本次候选、另行保留、待确认”。私有细节只留在本地。缺少上下文时写未知，不推断功能已经删除或已经上线。
2. **先审再跑。** 先看脚本、依赖、工作流、权限和素材。使用隔离环境、合成记录和无发布权限的测试配置。首次贡献者可能需要批准运行工作流，批准运行不等于批准代码。
3. **验证合并结果。** 在独立的干净工作树中以当前主线为起点试合并已审的 HEAD。记录候选树 `git write-tree` 的结果，确认待测文件已经暂存且无额外输入。逐处说明冲突两侧的意图、采用方案和验证方式。涉及未约定的删除、数据迁移、授权或兼容性争议时，保留原状交负责人决定。
4. **按影响走正常入口。** 例如新增菜单入口后，验证原有「关于项目」、设置、工坊仍可选中、进入和返回，检查 FPS 显示及结算反馈。涉及网页时核对实际响应的 JS 和 WASM，验证触控、键鼠、横竖屏及刷新读回。界面改动附脱敏前后截图。注明系统、浏览器、实机或模拟环境。
5. **核实审批。** `nanhu-owner-review` 仅当 PR 作者和来源仓库所有者均为主仓库所有者时免本人审批。其他投稿需要所有者在 GitHub 上批准当前 HEAD。不得用维护者身份重发他人投稿以绕过审批。追加提交、撤销批准或主线变化后，应重新核对当前结果。所有人都需通过 `nanhu-check` 和 `nanhu-owner-review`。
6. **确认交付。** 获得合并授权后，以复核过的 HEAD 执行 **Squash and merge**，保留真实作者及同意公开的共同署名。用 `git diff --exit-code 候选树SHA 实际合并提交SHA --` 核对内容。若不一致，先定位差异并复测，再考虑发版。合并报告分别列出已合并、已发布、未验证项。

## 标准版发布核对

仅在另有发版授权时执行。保持原创贡献的 MIT 许可和第三方署名。按以下顺序核对，保留上一版用于回退。

- **源码与版本**　从验证过的合并提交干净检出。核对 Cargo 包版本和锁文件、客户端更新码、网页请求、README、更新记录与标签。同名修订版也需递增构建号。确认标签指向实测提交。
- **产物**　独立生成 Windows 和 Web 构建，避免混用其他工作树的输出。运行 `python tools/package_standard.py`，解压核对标准版身份、文件清单和启动结果，检查本地专用素材与私人路径。核对 Release 的桌面包、网页包、地图及 `SHA256SUMS.txt`。
- **上线回查**　公开站点使用 `python tools/build_public_web.py` 生成独立版本目录和清单。先验资源再切换。分别从正式下载页按钮、固定入口和旧书签进入，核对实际落点、资源摘要、菜单、关于和 FPS。下载页版本、云端对象校验与完整客户端下载分开记录。受限或无法实测的项目标为未验证。
