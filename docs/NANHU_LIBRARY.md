# 南湖图书馆、厚德广场与博学广场

这次校正覆盖从理工大道到南门、从博学主楼经博学广场到图书馆北门的两条步行路线。沿用原作的近似米制坐标和主楼轮廓。馆内改动见[中庭、阅览区与补拍清单](NANHU_INTERIOR.md)。照片用于辨认结构与估计比例，模型用现有材质和几何图元生成，尚未现场测绘。

## 依据与取舍

| 位置 | 能确认的内容 | 仍需校正的部分 |
| --- | --- | --- |
| 南门与主阶 | [南立面近照](https://oss.gooood.cn/uploads/2018/05/003-library-of-south-lake-campus-of-wuhan-university-of-technology-china-by-architectural-design-and-research-institute-of-scut-960x405.jpg)与二层平面图显示“圖書館”立于中间石座，上半段楼梯从两侧通过 | 以竣工时为准，现状待核。字形按笔画简化，石座宽约 9.3 米、进深 6 米为模型值。沿用 36 级和 5.4 米高差 |
| 门廊与侧廊 | [华南理工大学建筑设计研究院供稿、邵峰摄影](https://www.gooood.cn/library-of-south-lake-campus-of-wuhan-university-of-technology-china-by-architectural-design-and-research-institute-of-scut.htm)中的入口、立面与剖面。双层挑梁，梁端印纹，东西铜屏下的内退空间 | 估算梁深、栏杆及幕墙分格。保留原作西侧攀爬设施、东侧阅读棚和缩小的南门导视牌 |
| 南侧两角与广场 | [灯箱与树木](https://oss.gooood.cn/uploads/2018/05/013-library-of-south-lake-campus-of-wuhan-university-of-technology-china-by-architectural-design-and-research-institute-of-scut-960x679.jpg)及[夜景细部](https://oss.gooood.cn/uploads/2018/05/014-library-of-south-lake-campus-of-wuhan-university-of-technology-china-by-architectural-design-and-research-institute-of-scut-960x515.jpg)能辨认三级灯箱、树支架和退台 | 灯箱图案是重新绘制的简化格纹。灯位、树种树距、铺地尺寸待拍。原作两座装饰雕塑及公告板移到两侧长椅附近，属于游戏布置 |
| 图书馆北门 | [校方近景](https://news.whut.edu.cn/xysh/202411/t20241107_1297750.shtml)可辨折板门廊、白色“心至楼”和金色“北大门”。[2026 年航拍](https://news.whut.edu.cn/zhxw/202610/W020261012524060327485.jpg)用于对齐墙体和广场 | 中轴放置红褐色斜墙、白色题字、低平台、短阶和绿篱。两翼长梯为暂定走法，墙两边下层开口的用途和通行方式待核 |
| 博学广场 | [2025 年航拍](https://news.whut.edu.cn/xysh/202510/W020251029319356662912.jpg)与[2026 年报道](https://news.whut.edu.cn/zhxw/202610/t20261012_1421476.shtml)用于判断广场轴线与铺装、树池、旗台的位置 | 中间保留空场，菱形与方格铺装共用一层。旗台、玻璃采光顶、道路两侧树池和绿地按照片估算。活动摊位不作常设设施 |

## 通行与验证

地图原点、入口触发点、六个下层入口以及游戏的玻璃门交互保持原位。南侧字台提供实际碰撞，离馆导航从较近的一侧绕行。平面地图也标出字台。地面和模型共用字台边界，校正时需同步复测通道。

- `src/library.rs` 定义局部原点、入口、字台边界和小地图。局部 +Z 朝南，+X 朝东。
- `src/library/houde.rs` 及同名子目录生成台阶、石台、字、方灯和广场设施。
- `src/library/houde/north.rs` 与 `north/motto.rs` 生成斜墙和题字。`src/boxue/plaza.rs`、`src/boxue/access.rs` 和 `src/campus.frag` 负责广场与两侧设施。
- `src/library/envelope.rs` 生成门廊、梁端、门头文字和侧立面。`src/identity.rs` 负责南门导视，`src/scenery.rs` 负责花木、装饰与灯晕。
- `src/main.rs` 和 `src/traversal.rs` 覆盖离馆引导、字台阻挡、两侧步行及跑步、开门和下层入口测试。

```powershell
cargo test --locked --release
cargo run --locked --release -- --survey target/library --library
```

共导出 20 个机位。北门和博学广场可对照文件名前缀为 `library-north` 的六张图。比较时两版使用相同的相机参数。自由漫游按 I 依次直达西侧、东侧和门口，F1 切换第一人称，G 操作玻璃门。

## 现场补拍

优先拍 F。手机 1× 横拍，镜头平视，保留台阶与地面的交界，尽量避开人脸、车牌和学号。

| 点位 | 张数 | 取景 |
| --- | --- | --- |
| A 南阶正中 | 1 | 向北拍全字台、左右楼梯和玻璃门 |
| B 南阶东侧 | 1 | 斜拍约 45°，保留字台侧面、台阶段落与灯柱脚 |
| C 南门平台 | 2 | 一张拍门楣与挑梁底部，一张向南回拍广场与道路 |
| D 东南转角 | 1 | 同框拍灯箱、树支架、花台和路缘 |
| E 西侧下层入口 | 1 | 向内拍顶棚、墙面和地面坡度 |
| F 北门两翼 | 每侧 3 张 | 从广场上楼的起点、转角或休息平台、到门口回望广场各一张。相邻两张保留一段重合的栏杆或墙面 |

如能数出总级数和中间休息平台段数，再量一级台阶的高度或一块铺砖的长边，就可用来校正照片中的相对尺度。
