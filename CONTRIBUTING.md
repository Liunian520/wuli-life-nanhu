# 一起完善武理人生-南湖

可以从[反馈入口](https://github.com/Liunian520/wuli-life-nanhu/issues/new/choose)开始。无需先写代码，提供一条能复现的路线也很有用。请先搜索是否已有相同问题，有新线索可以补充到已有讨论。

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
git switch -c fix/sidewalk-crossing
```

一次只解决一组相关问题。涉及地形和建筑时请同时核对画面、步行、车辆、导航与地图，说明哪些尺寸有依据，哪些是估算。新增中文文案时运行字体检查。缺字时可在 Windows 上运行 `python tools/font.py` 重新生成子集，该命令会将字形集合发送给字体服务。

### 提交前检查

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

如无法验证某个平台，请在 PR 中注明。提交前检查文件列表，只加入本次修改的源码、测试和相关说明。

```sh
git add -p
git diff --cached
git commit -m "调整过街线旁的路缘坡度"
git push -u origin fix/sidewalk-crossing
```

新增文件需要用 `git add 文件路径` 单独加入。在 GitHub 创建指向 `Liunian520/wuli-life-nanhu:main` 的 Pull Request，写明改动原因、复现步骤和验证结果。关联问题可以写 `Closes #123`。画面改动建议提供同一视角的前后截图。

### 评审和合并

- 首次贡献者的工作流可能需要维护者批准运行。批准运行和批准代码是两步。
- `nanhu-owner-review` 检查当前提交的审核记录。仓库所有者从自己的仓库发起 PR 可免自审。其他贡献者需等待所有者在 GitHub 上选择 **Approve**，检查会自动重跑。追加提交或撤销批准后需重新审核。
- 维护者检查来源、行为与回归风险。请在原分支继续修正，新的代码提交会触发复检和重新评审。
- 保持分支与主分支同步，处理完评审意见，等待 `nanhu-check` 通过。由维护者审核后使用 **Squash and merge** 合并。
- 提交的原创改动沿用仓库的 MIT 许可证。保留依赖原有的版权和许可证声明，勿提交密钥、未获许可的素材、私有数据或本地构建包。

### 标准版发布核对

在干净的公开检出目录中完成 README 的桌面和 Web 构建，确认版本号、网页更新请求、README 下载链接和更新记录一致。用 `python tools/package_standard.py` 生成下载文件。在临时目录解压两个包，检查启动、地图和操作，核对 `SHA256SUMS.txt`。将附件上传到与已验证主分支提交对应的 GitHub Release，保留历史版本。请勿把构建目录、原始模型、个人存档或凭据加入 Git。
