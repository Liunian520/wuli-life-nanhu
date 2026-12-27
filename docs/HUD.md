# 南湖游玩界面与讲解师

## 给新模式接入状态条与快捷栏

公共绘制组件在 [src/overlay.rs](../src/overlay.rs)。模式负责提供当前值和可执行动作，输入仍由游戏控制器处理。步行与载具可以参考 `overlay::campus`，带武器图标和冷却的模式可以参考 [入侵界面](../src/invasion/hud.rs)。

下面是绘制片段，假设当前模式已提供字体、生命比例和骑车状态。

```rust
use crate::overlay::{Hud, MINT, Mark, Slot};

let hud = Hud::new(font);
hud.identity("日常模式", "F6 讲解", &[("生命", health_ratio, MINT)]);
hud.dock(&[
    Slot::new("M", "地图", Mark::Map),
    Slot::new("F", if riding { "下车" } else { "电动车" }, Mark::Bike)
        .selected(riding),
]);
```

- `identity` 左上显示模式和状态。每一行用 0 到 1 的比例表示，右侧自动换算为百分数。无生命值的玩法可传空切片。
- `dock` 在底部居中排布。按实际绑定传入按键和短名称，`active` 表示当前选中，`ready` 表示可用，`fill` 是底边进度。冷却时可用 `1.0 - remaining / duration`，总时长须大于零。
- 需要武器贴图或倒计时时用 `dock_with`。回调只画图标区域，按键、名称和进度由组件绘制。窗口很窄时会省略图标，关键信息应保留在名称或状态栏中。
- 使用 `Hud` 方法时按逻辑坐标布局。直接调用绘图库时用 `Layout::rect` 转到屏幕坐标。`Layout::slot` 已返回屏幕坐标。
- 右上放任务或防区信息，左下留给小地图或弹量，右下放速度或战斗辅助信息。优先保留画面中央的视野。

## 增加讲解页

在 [src/tutor.rs](../src/tutor.rs) 的 `PAGES` 里添加 `Lesson`，给出主题、图标、问题、一句简介和三行操作提示。简介最多 35 字，每行的详细说明最多 30 字。修改顺序时同步检查 `initial` 的情境索引。侧栏现有空间可放九项，继续增加时应先加入分页或滚动，并同步更新命中区域。

在 [src/controls.rs](../src/controls.rs) 检查新绑定与已有按键的冲突。网页端还要检查 [web/controls.js](../web/controls.js) 和 `node tools/test_controls.cjs`。添加汉字后运行 `python tools/font.py --check` 检查字库。

## 回归检查

运行 `cargo test --locked --release action_slots_keep_clear_of_corner_panels` 和 `cargo test --locked --release guide_tracks_mode_and_keeps_targets_separate`。再用 800×450 与 1920×1080 实测以下操作。

1. 在博学广场靠近讲解师按 G，用鼠标点主题，按方向键切页，按 Enter 继续，按 Esc 退出。
2. 骑行、环校计时和入侵时按 F6，检查默认主题、世界暂停和退出后的操作恢复。
3. 切换视角和载具，检查快捷栏选中状态、速度与地图。释放技能后检查名称、冷却和可用状态。
