# 物理楼、力学楼与博学东楼两侧坡地

复核基于 v1.7.1。保留[前次楼体定位](SURVEY.md)和室外到达点，改动由公共场景生成。照片、全景、航片只供比对，游戏运行不请求这些站点。

## 东侧看理科楼群

[两楼同框照片](https://youimg1.c-ctrip.com/target/100d180000013o78cE0EB.jpg)中，镜头朝向图书馆，左边是南排物理楼，右边是北排力学楼。[路边视角](https://map.baidu.com/@12728689.18,3548040.96,21z,87t,-11.31h#panoid=09000200121706161346189712N&panotype=street&heading=247.51&pitch=-0.02)也能认出这个次序。两处字墙都靠各自东立面的南端。对照[校教育发展基金会资料](https://edf.whut.edu.cn/jjh/category_article/1318/51)与[建筑俯视图](https://livingatlas.arcgis.com/wayback/#mapCenter=114.33007,30.51208,19)定位。

| 观察位置 | 能从照片辨认的构件 | 本地复现与限制 |
| --- | --- | --- |
| 东端 | 竖排楼名、凹进的外廊、分层挑台、凸出的高玻璃楼梯间、小窗与两条竖窗带 | 补物理楼字，移力学楼字，撤去两块院内大横牌。楼板进深、字高、窗格数量依据比例估算。 |
| [物理楼南侧](https://map.baidu.com/@12728581.63,3548010,21z,87t,-101.85h#panoid=09000200121706161347265512N&panotype=street&heading=56.78&pitch=-0.02)、[力学楼背面](https://map.baidu.com/@12728535.95,3548117.89,21z,87t,87.71h#panoid=09000200121706161346574902N&panotype=street&heading=148.49&pitch=-0.02) | 下密上疏的柱网、后退窗面、灰绿色栏杆、矮绿篱 | 用同组开间规则恢复两栋长边。遮挡处的窗数、后勤门宽、屋顶采光构件仅作近似。 |
| [数统楼方向](https://map.baidu.com/@12728631.62,3548096.85,21z,87t,78.3h#panoid=09000200121706161346405602N&panotype=street&heading=281.7&pitch=0)、[桥底](https://map.baidu.com/@12728593.99,3548104.97,21z,87t,74.16h#panoid=09000200121706161346473562N&panotype=street&heading=285.83&pitch=0) | 北侧连廊有三组分格窗和承重墩。两栋实验楼之间的另一座连廊在同框照片中有通透栏杆 | 分开建两种结构，保留东西通道。三维桥板有碰撞，二维导航只阻挡落地桥墩。 |
| [东侧绿岛](https://map.baidu.com/@12728694.26,3548070.03,21z,87t,-9.7h#panoid=09000200121706161346228542N&panotype=street&heading=245.9&pitch=-0.02)、[物理楼南侧车棚](https://map.baidu.com/@12728543.55,3548018.01,21z,87t,-101.94h#panoid=09000200121706161347211262N&panotype=street&heading=259.41&pitch=-0.01) | 东侧围栏内有单柱托起的分块顶面，南侧有沿车道延伸的浅色棚 | 分别建模。顶面用途、实际车位数和现时停车状态未确认。 |

## 东楼周边与梅岭

以博学东楼、湖岸和两个环岛区分观察方向。对照[湖区历史影像](https://livingatlas.arcgis.com/wayback/#mapCenter=114.33127,30.51455,19)的 2014-12-03、2022-06-08 批次和较新的树冠覆盖。日期指底图批次。旧影像较易辨认铺装轮廓，不能据此认定每条小径今天的宽度与走向。

- [东楼小环岛往西的街景](https://map.baidu.com/@12728688.57,3548314.13,21z,87t,84.14h#panoid=09000200121706161412364492N&panotype=street&heading=230.8&pitch=-0.02)有连续深色地被和圆冠绿灌。沿南侧坡脚补入相间的绿化带，避开原台阶、雕塑与通路。没有把临时横幅、车辆和路人做成常驻摆设。
- [标注“在梅岭”的组图](https://e.weibo.com/mediaprofile/article/detail?aid=3428098&uid=2921242890)可见浅色与青灰拼石路面、草坡矮石、深色顶帽园灯和矮花池。按山坡高度逐块生成路面，在靠梅岭路的湖岸分岔接两条上路通道。路口平缓过渡，保留龙韵湖题名石两侧的通路和原有梅岭石。花池、灯、石的位置和数量为场景估算，地面照未给出精确机位。
- 学校的[绿化报道](https://news.whut.edu.cn/zhxw/202403/t20240312_986601.shtml)提及宫粉梅与绿萼梅，[花木组图](https://news.whut.edu.cn/xysh/201604/t20160406_838428.shtml)区分了岭上梅花和坡脚白色、淡紫红色玉兰。以花期景象近似表现，植株位置与花期重叠未经逐株、逐日核实。

## 复核

桌面构建后运行 `nanhu.exe --survey target/science --science` 可输出 21 个视角。先看 twin、phys、mech，再看 lane、bridge、under、shelter。opposite 对照东楼路口，fork、path、crest、hillplan 对照梅岭。另用 `--park` 检查原有观景点。

- `both_labs_have_vertical_names_on_the_south_blades` 检查两组文字的方位和顺序。
- `science_spans_and_meiling_approaches_are_passable` 检查桥板、桥墩、棚柱与园灯的实体，双向走通两条院路、南侧车道、两条梅岭路出入口及临湖上坡路线。
