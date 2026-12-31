# 地图校正与场景验证

模型使用近似米制坐标，原点靠近南湖图书馆。X 沿地图向右，Z 沿校园主轴向卓越门，Y 表示高度。场景根据校园地图、南湖 56889 全景与后期俯视影像建模，未逐栋测绘。楼顶和树冠在斜拍中存在位移，优先对照入口、道路交点与地面边线。不同年份的建筑和施工区可能不同。

## v1.7.6 之后的复核 · 两栋实验楼的室外出入口与理科楼群道路

本轮对照公开版 `5b153a6`。下文分别标明图纸尺寸、地面实景和俯视拟合值。施工、拍摄和影像发布的日期可能不同。地图仍用于室外漫游，未核实的楼内空间不开放。

### 先辨清一期与二期

[学校教育发展基金会项目页](https://edf.whut.edu.cn/jjh/category_article/1321/10)有两幅可放大查看的原图。[总平面图](https://alumni.whut.edu.cn/upload/wxb/static/2023/02/24/ad35fbf0787b49dd95c8bd4317e2fec0.jpg)把东侧一长一短两栋标为**一期 1 号、2 号实验楼**，西北侧六层楼为一期 3 号楼。图上的 2 号楼与后续二期是两个不同对象。[两栋一层平面图](https://alumni.whut.edu.cn/upload/wxb/static/2023/02/24/d7500ff1ab244e92ba63b2aced0a231b.jpg)右上角“北”字在指北针左端，结合左下角小总图、长楼南侧的横巷和[建成屋面](https://livingatlas.arcgis.com/wayback/#mapCenter=114.32978,30.50967,19&mode=explore&active=10842)判断，**两张一层图的下边都是西墙**。图签日期为 2021 年 5 月，属于设计依据。不能据此声称已拿到竣工图。

| 一期位置 | 图上可复核的内容 | 游戏对应 |
| --- | --- | --- |
| 1 号楼西侧靠北 | 2、3 轴间，门宽 3.60 米，室外坡下端宽 4.60 米，进深 3 米，高差 0.30 米 | Z 约 131.75，向西下坡，坡度 1∶10 |
| 1 号楼西侧中段 | 8、9 轴间，门宽 3.60 米，平台宽 6.20 米，进深 2.40 米。图注为两步，踏面 300 毫米，单级 142.5 毫米，平台标高 −0.015 米 | Z 约 183.35，平台相对室外高 0.285 米，正面与侧边有踏步，按雨篷投影做上盖 |
| 2 号楼西侧 | 3、4 轴间，门宽 4.20 米，坡下端宽 5.60 米，进深 3 米，高差 0.30 米 | Z 约 258.85，向西下坡，坡度 1∶10。室内楼梯没有搬到西墙外 |
| 1 号楼其余各面 | 东面两处小门夹一处较宽坡道，南面西端附近两组门和短阶。北面图上没有相同的门前平台 | 东、西和南面合计 7 处，东侧原导航点对齐宽坡道。北面不加对称门 |
| 2 号楼其余各面 | 东西相对的侧门前都有坡道，南北端各有一处宽坡道和一处小门短阶。两端大门横向错开 | 四面合计 6 处，保留朝南的导航点。门扇颜色、雨篷厚度和卷帘分格为近似 |

总图中两栋宽约 41.7 米，长分别约 103.1、54.6 米。保持 v1.7.6 的中心点，按标注调整外轮廓、墙体碰撞和导航边界。总图建筑高度标注与此前根据报道拟合的高度有差异，本轮保留模型原有的 24 米屋顶上限。施工后的开门状态、面材、门牌和台阶维修情况均未知。所有门前地形与角色、载具高度取自同一组参数。保留楼体的实体边界，不把外门作为穿墙通道。

[武汉市政府报道的外景原图](https://www.wuhan.gov.cn/sy/whyw/202602/W020260228303592698508.jpg)右缘能看到西墙底部浅色边框、红褐色面和相邻深色窄格、两株小树与一根高低双臂灯。只在可见段补细节。树位、灯臂方向和边框深度为拟合，红褐色面没有当成新增门。[湖北广电视频](https://www.cn3x.com.cn/article/202603/14/c869307.html)约 41 秒及 65 秒和[湖北日报视频](https://news.hubeidaily.net/pc/c_5186021.html)约 6 秒主要拍到室内，不能验证踏步竣工数量。

### 二期外墙逐面复核

| 待核位置 | 这次查到的证据和处理 |
| --- | --- |
| 北排靠一期一侧、北排院内面 | [较早航拍约 33 秒](https://www.bilibili.com/video/BV1Lz4y1V7xk/?t=33)仍有施工遮挡。[后期俯视图](https://livingatlas.arcgis.com/wayback/#mapCenter=114.32892,30.51007,19&mode=explore&active=12718)能复核楼板折角，无法看清门槛或墙下高差。保留原有折角和楼间通行空间 |
| 南排背面、南排外侧 | [施工方的地下室封顶报道](https://4cd.cscec.com/xwzx/yxdt/202511/3912193.html)标有项目效果图。[工程进度](https://m.cbi360.net/dinggc/project/4301257599984074755.html)与[室内精装公告](https://www.hbbidcloud.cn/shengbenji/zbygg/20260209/8de35898-f943-4c42-8b6a-78bc3ff638cb.html)未提供竣工室外立面。南侧原落点仍按游戏近似处理 |
| 东、西折返、架空处、地下出入口 | [规划条件核实测量成交公告](https://www.arrbid.com/biddetail/2026-8F1FD25EFE3D4710A94F26782FF32618.html)能确认委托事项，未附可量取的测绘成果。保持原架空通道，不增设门、挡土墙、车库坡道或室外梯 |

### 道路、过街线与分道护栏

- 一期总平面图标有西侧纵路 6 米、两实验楼之间横路 4 米。与[两楼路口](https://livingatlas.arcgis.com/wayback/#mapCenter=114.32934,30.50960,19&mode=explore&active=12718)和[横路东口](https://livingatlas.arcgis.com/wayback/#mapCenter=114.32995,30.50950,19&mode=explore&active=10842)对照，横路改为窄车行通道。纵路新增三组过街线，一组在一期与二期之间，另两组分列两楼横路的南北侧。横路东端补一组。阴影中可见的重复亮条与无遮挡处的条纹方向及间距一致，未按白线推断楼梯或护栏。
- [大创路北口](https://livingatlas.arcgis.com/wayback/#mapCenter=114.33202,30.51216,19&mode=explore&active=10842)、[中段步道口](https://livingatlas.arcgis.com/wayback/#mapCenter=114.33189,30.51159,19&mode=explore&active=12718)、[南口](https://livingatlas.arcgis.com/wayback/#mapCenter=114.33178,30.51113,19&mode=explore&active=10842)逐个对齐，按 3、2、3 组过街线处理。中间只在纵路两侧画线。另补[图书馆东南侧路口](https://livingatlas.arcgis.com/wayback/#mapCenter=114.32861,30.51099,19&mode=explore&active=10842)西口的一组。共增加 13 组过街线，路面和地图共用位置。
- 对照两个影像版本，以 19 级瓦片在当地约 0.257 米每像素估算。主路清晰段约 31 至 35 像素，保留 8.4 米。两条东西向支路和[西侧楼间支路东段](https://livingatlas.arcgis.com/wayback/#mapCenter=114.33056,30.51174,19&mode=explore&active=10842)的可辨宽度约 22 至 25 像素，游戏采用 6.2 米，保持车行属性。路旁停车硬地不计入宽度。遮挡较重的南侧停车支路、东侧回车场和西支路远端沿用旧宽度。画面配准以各交叉口为基准，未把整条街拉伸到同一比例。
- [向北行驶的记录 01:34–01:44](https://www.bilibili.com/video/BV1d8411F7Lq/?t=94)里西侧先断，西栏恢复时东栏才断。[01:44–01:56](https://www.bilibili.com/video/BV1d8411F7Lq/?t=104)两侧继续到环岛前。配合[骑行记录](https://www.bilibili.com/video/BV1A64y167Uo/?t=265)核对方向。西侧开口在游戏 Z 约 −73 至 −59，东侧约 −108 至 −94。端点按车道和转弯空间拟合。保留山侧步道接人行道，去掉穿向机动车道的额外断口。护栏网格、红色骑行道、地图、人物和载具的碰撞共用端点。

复查使用 `nanhu --survey <目录> --dividers` 的 71 个机位。西墙看 `west_steps`、`west_platform`、`west_ramp`、`tunnel_ramp`，横巷看 `twin_steps`、`tunnel_link`、`lab_alley`，护栏看 `lab_turns`、`lab_west_turn`、`lab_east_turn`，过街线看 `park_north`、`park_path`、`park_south`、`lab_pass`、`plaza_elbow`。图纸、照片和视频均只用于核对，未打入游戏。

## v1.7.5 之后的复核 · 实验楼西墙、二期院落和雄楚门

这轮以 v1.7.5 公开提交 `9b30eb4` 为底图。建筑按相对位置称呼，不把备案楼号或学院名称直接套在单栋上。下列数字用于游戏几何和通行测试，不能作为竣工尺寸。校图和影像的地理北与游戏的 −Z 方向有夹角。

### 哪些照片拍到了西面

- [武汉市政府转载的长江日报现场报道](https://www.wuhan.gov.cn/sy/whyw/202602/t20260228_2733051.shtml)中的[建筑外景原图](https://www.wuhan.gov.cn/sy/whyw/202602/W020260228303592698508.jpg)可同时看到北排教学楼的西南角、向东延伸的南立面和画面最右边实验楼的一小段。用[一期俯视图](https://livingatlas.arcgis.com/wayback/#mapCenter=114.32988,30.50978,19&mode=explore&active=10842)核对折角、两楼净距及拍摄方向。[极目新闻](https://www.ctdsb.net/c1673_202602/2672206.html)也刊出同一构图，按一张外景计。
- [风洞大厅全景原图](https://www.wuhan.gov.cn/sy/whyw/202602/W020260228303593521441.jpg)为 2∶1 全景。把经度方向每隔 90° 展成透视视角，逐面对照柱间空档。两面较长的墙都能看到上短下长的竖窗，一端留白较大。端墙两侧的窗组少于中间，长短边比例及窗列与短实验楼的屋面、东墙和南端吻合。由此判断短楼西墙也有这组窗。照片本身没有标注方位和楼号。
- [极目新闻视频](https://www.ctdsb.net/c1673_202602/2672206.html)约 7.5 秒和[湖北日报视频](https://news.hubeidaily.net/pc/c_5186021.html)约 5.8 至 6.5 秒可以复查室内柱网和竖窗。视频均未拍到能定位的西门外台阶。全景中的金属楼梯在室内。

| 位置 | 实景支持的改动 | 仍需核实 |
| --- | --- | --- |
| 北排折角 | 将转角玻璃、两面分段的红褐色竖片、厚白边框和底部方孔连起来。南廊按下密上疏的开间重排，增加窗套和栏杆。 | 竖片数量、窗框深度、层高和栏杆间距为拟合。 |
| 长实验楼西面 | 北段去掉连续高横窗，先留实墙，之后做外景右缘的一窄一宽两列窗及下方红褐色面。 | 第二列有裁切。不能把红色面直接认作门。后续大段被遮挡，沿用原有高窗近似，未将东侧 34 个间隔复制过去。 |
| 短实验楼西面 | 按全景两面长墙的窗组、东侧投影及两端留白，取约 17 个间隔，上下两段分别处理宽窄、钢框和窗台。 | 西面分组方向为比对推断，地面出入口、踏步和雨棚尚无法定位。 |

### 二期实际轮廓与施工状态

[施工单位的中标图](https://4cd.cscec.com/xwzx/yxdt/202412/3837882.html)与[地下室封顶报道](https://4cd.cscec.com/xwzx/yxdt/202511/3912193.html)配图相同，后者标注为效果图。[2026 年 10 月项目进度](https://m.cbi360.net/dinggc/project/4301257599984074755.html)记载主体完成、室内装修中。[12 月 14 日规划条件核实测量成交公告](https://www.arrbid.com/biddetail/2026-8F1FD25EFE3D4710A94F26782FF32618.html)能确认已委托测量，公告未附测绘成果、竣工立面或背面门位。

[施工中俯视](https://livingatlas.arcgis.com/wayback/#mapCenter=114.32892,30.51007,19&mode=explore&active=12718)可辨两条横向楼板和向院内伸出的错位短翼。沿校园主轴校正后，主段长约 300 至 310 像素、进深约 90 至 96 像素。北排向南的折返宽约 61 至 65 像素，南排向北的折返约 45 至 48 像素。以一期西端、长实验楼和两排间隙为参照，主体取 80×24 和 80×24.5 米，两侧折返分别取 16×16 和 12×10 米。裁掉相交处穿进短翼的窗带和屋面女儿墙，并按两端间距衔接既有连廊。地面碰撞、导航、小地图和楼体共用同一组轮廓。

未找到能同时辨认楼号、方向和门槛的二期竣工背面照片。原有西、南到达点和架空通行保持可用，门扇、连廊、屋顶绿化仍沿用方案近似。未将塔吊、临时围护、楼板孔洞、绿化方案或施工出入口当成永久实物。

### 过街线、路缘与护栏

比对 Wayback 第 19 级瓦片，按约 0.257 米/像素估算。先对正道路，再读多处横截面，剔除铺砖、树池和阴影。发布批次不代表拍摄日期。视角和遮挡使边线存在数个像素的误差。

| 路段 | 影像依据 | 模型取值与处理 |
| --- | --- | --- |
| 博学楼群前东西路 | [西段](https://livingatlas.arcgis.com/wayback/#mapCenter=114.32657,30.51424,19&mode=explore&active=10842)和[东段](https://livingatlas.arcgis.com/wayback/#mapCenter=114.33020,30.51353,19&mode=explore&active=12718)可见的路缘间约 30 至 34 像素。 | 两环岛之间从 12 米收为 8.2 米。过街线和减速带随车行道缩短，保留人行区。 |
| 土建楼与两栋实验楼之间 | [北端](https://livingatlas.arcgis.com/wayback/#mapCenter=114.32959,30.51073,19&mode=explore&active=10842)能辨支路口白条。[短楼西南角](https://livingatlas.arcgis.com/wayback/#mapCenter=114.32922,30.50911,19&mode=explore&active=12718)有独立的横向白条，横跨约 20 至 24 像素。 | X=188 至南侧支路由 5 米步道改为约 5.8 米车行道，Z=96、285 画过街线。未把南面的工地通道铺成校内干路。北口原有两端护栏留口足够，未擅自延长。[图书馆东侧](https://livingatlas.arcgis.com/wayback/#mapCenter=114.32865,30.51110,19&mode=explore&active=12718)另补 (84, 74) 过街线。 |
| 雄楚门与大环岛 | [较早俯视](https://livingatlas.arcgis.com/wayback/#mapCenter=114.33264,30.51441,19&mode=explore&active=10842)与[另一批影像](https://livingatlas.arcgis.com/wayback/#mapCenter=114.33264,30.51441,19&mode=explore&active=12718)均可辨跨两幅路面的整条过街线及西北支路过街线。前者距环心约 180 像素，分隔岛圆头在其后。入校侧比出校侧宽。 | 环心绿岛半径约 25 米。入校侧约 15.4 米、中央约 17.2 米、出校侧约 10 米。大过街线距环心约 46 米，西北支路约 48 米。栏尾距环心约 53 米，留出过街线外的白实线，与[原有步行记录](https://www.bilibili.com/video/BV1nt411j7iV/?t=36)顺序一致。出校侧没有添加镜像护栏。 |

雄楚门近岗亭路幅仍向原有门洞收束。收束角度、岛尾长度、压脚退距和用于玩法的减速带位置均属游戏适配。已有游戏岗亭和配套补给点调整至过街线附近，避免派车时横穿实体隔栏，不代表校园岗亭的实测位置。理科楼群一侧的树影和楼间遮挡无法确定各节栏杆的实际端点，未按斑马线反推新护栏。

复查时运行 `nanhu --survey <目录> --dividers`，共 48 个机位。西面用 west_long、west_slots、west_short，北排用 corner_grid、south_grid，院落用 yard、court_east、court_west，道路用 hall_lane、west_break、west_arm、north_gate、gate_lanes、west_approach。对照页只收录游戏画面，外部图片与视频未加入游戏。

## v1.7.4 之后的复核 · 实训中心、越园支路与环岛

下列取值用于公共场景。对同一路段，以这里的复核为准。早期记录保留当时的证据与判断。图中的方位沿游戏主轴描述，建筑按相对位置称呼，未将备案楼号强行对应到某栋楼。

### 哪些是建成实物

[洪山区竣工备案第 17 页](https://www.hongshan.gov.cn/xxgk/jbxxgk/zdjsxm/xmjg/202412/P020241217531531076694.pdf#page=17)列出一期三栋。[消防验收表第 23 项](https://www.hongshan.gov.cn/xxgk/jbxxgk/xk/xzxkjg/202503/t20250320_2554863.shtml)记载一期于 2024 年 11 月 19 日验收合格，[校方年度回顾](https://www.whut.edu.cn/xxdt/202512/t20251231_1382872.shtm)也确认一期落成。

对照 [一期东墙可见的影像](https://livingatlas.arcgis.com/wayback/#mapCenter=114.32988,30.50978,19&mode=explore&active=10842)与[能看到南端和院内施工的影像](https://livingatlas.arcgis.com/wayback/#mapCenter=114.32962,30.50970,19&mode=explore&active=12718)。10842、12718 是 Esri World Imagery Wayback 发布批次，不能当作拍摄日期。沿校园轴线旋转约 11.3° 后，用地面转角、路缘和过街线对齐。楼顶相对墙脚的位移只用于比较高度，不能直接拿楼顶外沿定位地面门洞。

| 对象 | 影像能支持的部分 | 落地方式与保留的不确定性 |
| --- | --- | --- |
| 北排折形教学楼 | 东山墙能辨出三列错宽小窗，折角内侧有成组开窗，屋面有高低变化。 | 补上原本空白的端墙与内折面，沿既有层高布窗。未据此加开背门。 |
| 长、短实验楼 | [武汉市政府转载的现场报道](https://www.wuhan.gov.cn/sy/whyw/202603/t20260317_2740746.shtml)与[极目新闻现场报道](https://www.ctdsb.net/c1673_202602/2672206.html)均给出风洞所在实验楼约 24 米。10842 图中两栋东侧从檐口到墙脚的横向投影均约 55 像素，12718 中两栋南端投影也相近。 | 两栋按屋面加女儿墙约 24 米拟合。报道只确认了其中一栋的高度，另一栋取相近高度。未确认风洞所在楼号。 |
| 两栋实验楼东侧与南端 | 东侧为上短下长的密集竖窗，长楼北端有实墙和小窗。南端开窗分簇，短楼靠两端的窗组更窄。 | 东侧以约 34、17 个间隔表现疏密。短楼南面按 2、3、3、3、2 分组。长短楼屋面的成对横带分别取 8、4 排。窗数、材质、窗框和门扇均为近似。 |
| 临路铺装与到达点 | 长楼东侧一处铺装偏北，短楼南侧铺装偏东，附近有斑马线。地面痕迹能约束朝向和位置，不能确认主次门、开放状态或雨棚尺寸。 | 沿外墙移动已有入口和导航。长楼东侧取 (236.5, 155)，短楼南侧取 (224, 290.5)，后者的铺装到路缘截止，导航落在路内侧的人行区。另两处东侧浅色平台只做铺装，无新增门洞。 |
| 院落二期及实验楼西侧 | [施工方项目图](https://4cd.cscec.com/xwzx/yxdt/202412/3837882.html)为设计资料。[2026 年 10 月的工程进度资料](https://m.cbi360.net/dinggc/project/4301257599984074755.html)提到室内装修，俯视图中仍有施工状态。 | 暂保留上一轮近似轮廓。二期背墙、架空层出入口、楼梯、挡土墙及两栋实验楼西侧的门窗仍缺少可定位的竣工近景。 |

### 道路与护栏

下表用第 19 级 256 像素瓦片，比例约 0.257 米/像素。沿垂直于道路的方向读取多处截面，车行宽度不含人行道。树影、拍摄角度和图像分辨率会影响两侧边线，每侧读数相差两三个像素就可能改变一米左右的总宽。游戏中的小数用于对齐碰撞和标线。

| 路段 | 依据 | 公共场景 |
| --- | --- | --- |
| 越园与两栋实验楼之间 | 上述两批影像沿东侧路缘能读到约 20 至 25 像素的路面，短楼南侧约 20 至 23 像素。南墙至支路中线约 30 像素。 | X=254、Z=87 至 322 段由 11 收为 6.2 米。短楼南侧支路移至 Z=298，取 5.6 米，斑马线靠东端 X=229。保留西侧连接。两条窄路在导航和通行判断中均按车道处理。 |
| 理科楼至小环岛 | 对照[较早的环岛影像](https://livingatlas.arcgis.com/wayback/#mapCenter=114.33184,30.51387,19&mode=explore&active=25982)与[另一期环岛影像](https://livingatlas.arcgis.com/wayback/#mapCenter=114.33184,30.51387,19&mode=explore&active=10842)。南臂过街线距环心约 155 至 160 像素。白栏和端桶的先后关系沿用下文的行车记录，本轮未取得能逐节复核的新正视图。 | 南臂斑马线由距圆心 29.5 米改为 40.5 米，沿直道再退约 7 米起栏，保留两侧端桶。护栏外红色路面随栏段断开，过街口和支路缺口可穿行。7 米为通行拟合。其余未辨清的缺口不改。 |
| 小环岛至雄楚门内大环岛 | 斜向连接段两侧路缘间约 90 至 96 像素，中间有停车区、三处相邻绿化和一处间隔绿化。 | 总宽由 19 改为 23.6 米，中央约 8.8 米，两侧各约 7.4 米。补近小环岛一端的过街线，分开通行带、车位线及树池。车位分格只示意排列。 |
| 卓越门至体育场 | [荆楚网航拍开头约 6 秒](https://edu.cnhubei.com/xwxc/2025-04/28/c19137418.html)对照[南端路口俯视](https://livingatlas.arcgis.com/wayback/#mapCenter=114.32648,30.50667,19&mode=explore&active=12718)和[历史图](https://livingatlas.arcgis.com/wayback/#mapCenter=114.32648,30.50667,19&mode=explore&active=10842)。含中央绿化约 120 至 128 像素。 | 两侧各 10.8 米，中央绿化约 10.2 米。体育场支路口保留两道过街线，其间复原黄色网格，调整减速带和两侧车道位置。未外推新护栏。 |

同一套轮廓用于各模式。移动越园骑行并线点、附近两排共享车位和配送轨迹，给窄路上的并行车辆留出碰撞间距。游戏路障、绿化和铺装由程序生成。外部影像仅供比对，未作为纹理或附件加入游戏。

运行 `nanhu --survey <目录> --dividers` 可导出 34 个固定视角。新增 east_slots、east_apron、south_apron、short_east、rear_notch、rear_end 用于检查楼体与门前，drive、link、gym_box、south_arm 用于复查路缘、停车区和过街净空。

## 校内分道护栏与过街口

以[南湖校图](https://gis.whut.edu.cn/index.shtml)和[道路命名说明](https://www.sohu.com/a/423952279_816053)区分地面道路、门内车道和文荟街下穿段。按下列行车顺序核对影像，再将能定位的区段投到游戏道路上。

| 路段 | 现场依据 | 模型处理 |
| --- | --- | --- |
| 图书馆东侧的理工大道 | [行车记录 00:35–01:06](https://www.bilibili.com/video/BV1d8411F7Lq/?t=35)中，从图书馆一侧转入后，车道两侧均有弧顶白栏，外侧有人骑车，中间为双黄线和红白色分隔柱。前方绿化分开两股车流，随后左转。[路口俯视](https://livingatlas.arcgis.com/wayback/#mapCenter=114.33070,30.51139,18&mode=explore&active=25982)可以对照转向。 | 沿 Z=87 两边分段布栏，过街线和 X=188 的南侧支路保留通行空间。只在前段增加中央分隔柱。东端按[00:52–01:05](https://www.bilibili.com/video/BV1d8411F7Lq/?t=52)补斜纹导流线、低绿化带、左转箭头、端桶和转弯前的斑马线。车道和护栏沿三角形绿化带两边展开，具体拟合方法见下文。 |
| 理科楼群至博学东楼东侧环岛 | [骑行约 04:38](https://www.bilibili.com/video/BV1A64y167Uo/?t=278)显示过街口、带配重脚的白栏和端桶。[05:06 至 05:33](https://www.bilibili.com/video/BV1A64y167Uo/?t=306)可见环岛前收口及转弯后的博学东楼。较晚的[行车记录 01:13–01:58](https://www.bilibili.com/video/BV1d8411F7Lq/?t=73)能同时看到对向汽车和两侧分隔，配合[楼间支路和小环岛](https://livingatlas.arcgis.com/wayback/#mapCenter=114.33125,30.51231,19)定位。 | 沿 X=254 留出两条外侧骑行通道，Z=7 附近补过街线。按现有院路和路缘留口，靠环岛前结束。[01:36–01:44](https://www.bilibili.com/video/BV1d8411F7Lq/?t=96)能看清对向来车一侧先断开，随后另一侧有出入。两处支路的实际缺口长度不足以量定，沿用拟合开口。[01:54–01:58](https://www.bilibili.com/video/BV1d8411F7Lq/?t=114)两侧端桶后是过街区域，补齐东侧端桶和南臂过街线。没有把旧镜头中靠黄线的一排栏另叠在双向车流之间。 |
| 雄楚门入校方向 | [从校名墙步行向内 00:08–00:43](https://www.bilibili.com/video/BV1nt411j7iV/?t=8)可见黑脚弧顶栏和外侧窄道，过栏尾后才到过街线。[门内俯视](https://livingatlas.arcgis.com/wayback/#mapCenter=114.33240,30.51424,19)用于对照分隔岛和车道弯折。 | 校名墙一侧沿车道转折放置一排，在大环岛前收口。[00:36–00:50](https://www.bilibili.com/video/BV1nt411j7iV/?t=36)可见栏尾与过街线之间仍有一段白实线，补画实线和入校侧斑马线。原有花坛围栏独立保留。没有向出校侧镜像复制。 |

小环岛东侧单独按中央分隔处理。[从环岛看入口](https://map.baidu.com/@12728744.22,3548289.7,21z,87t,-13.75h#panoid=09000200121706161349373592N&panotype=street&heading=101.66&pitch=-0.01)、[入口回望](https://map.baidu.com/@12728765.41,3548267.96,21z,87t,-108.29h#panoid=09000200121706161349591722N&panotype=street&heading=284.12&pitch=-0.03)和[弯道近景](https://map.baidu.com/@12728765.41,3548267.96,21z,87t,-108.29h#panoid=09000200121706161349591722N&panotype=street&heading=108.29&pitch=0)显示，斑马线横穿引道，栏杆从过街线外开始，白色弧顶配黄色底座。[再往东](https://map.baidu.com/@12728812.82,3548269.72,21z,87t,103.45h#panoid=09000200121706161412133942N&panotype=street&heading=72.38&pitch=-0.03)可见早期栏尾，后拍的[车内记录 02:05–02:30](https://www.bilibili.com/video/BV1d8411F7Lq/?t=125)中栏杆延伸更远。只沿现有弯道建连续段，在大创路接入前留口。当前模型的后段仍是地面道路，未按街景推测地下净高、道闸运行或临时锥桶位置。

本轮新增的过街线均以游戏道路为参照。理工大道东段在 X=239，小环岛南臂复核后在 Z=−172.5，东臂在 (279.6, −199.4)，雄楚门入校侧在 (378.131, −359.391)。坐标仅供游戏内回查。理工大道以西、宿舍区其他道路和文荟街没有新增推定的护栏。文荟街与校内路网分开，单独一帧的白栏、施工围挡或临时路障不能证明现有校园常设分隔。

白色弧顶、两道横杆、压脚、端桶和分隔柱为程序建模。以既有车道作尺度参照，栏高约 0.96 米，每节约 3 米。上述影像年份不同，不能证明今天的逐节数量、开口坐标、配色或临时设施位置。栏尾、支路退距和警示物数量按游戏通行空间拟合，未把临时施工围挡或市政道路护栏复制进校园。

公共场景、碰撞、通学小地图使用 `src/campus/dividers.rs` 的同一组线段。导航和车流在路口进入各自的通道。雄楚门附近的游戏岗亭、补给点和一处道具箱移至栏外，均为玩法设施。桌面端运行 `nanhu --survey <目录> --dividers`，可复查理工大道（eastbound、ride、island、turn）、理科楼群（avenue、opening、post）、环岛（hill、circle）、东侧引道（ramp、ramp_return、ramp_plan）和雄楚门（gate、entry）十四个视角。

## 路面宽度与东端分流复核

校内理工大道与校外南湖大道分开核对。对照[路口俯视](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3295,30.5111,19&mode=explore&active=25982)、[东侧南北向道路](https://livingatlas.arcgis.com/wayback/#mapCenter=114.33070,30.51139,19&mode=explore&active=25982)和前述行车、骑行记录。按校园主轴消去约 11° 的偏转，在北纬 30.51° 附近以 256 像素瓦片、第 19 级约 0.257 米/像素作比例参考。以两侧路缘为界，避开树影较重的位置。旧影像的绿岛与后来视频中的栏杆分别核对，不能按同一天解释。

| 断面 | 影像与误差 | 共享场景取值 |
| --- | --- | --- |
| 图书馆东侧直段、理科楼群外 | 横截面约 45 至 50 像素，合约 11.6 至 12.9 米。树冠、车影与路缘混合像素会引入误差。 | 原为 11，改为 12.2。护栏轴线距中线 3.55，每侧至路缘约 2.55，骑行中心距中线 4.825。栏脚、标线占用部分宽度。 |
| 理工大道转弯前 | 两侧路缘分别外移，沿斜纹区到过街线前，路缘外包宽度约 90 像素，含绿岛。 | X=196 至 232 两侧各外移 5.4。最宽处约 23，包含中央绿化。绿岛、导流线、两侧分道栏、减速带、护栏外骑行轨迹和斑马线随之调整。过街线前结束护栏。 |
| 小环岛东侧、雄楚门、宿舍区及其他道路 | 分别可见对向分隔、进校支道和其他支路，缺少足够清晰且同年代的两侧路缘。 | v1.7.4 当时保留原宽，后续能定位的区段见页首复核。地面引道不代表已复刻下穿空间。 |

这里的数字均为美术与通行拟合。斜率、栏尾间距和过街线宽度未经现场测量。用 `--survey <目录> --dividers` 可查看 fork、island、rider_turn、opening 与 circle 机位。

## 土建学院南湖楼群复核

- [洪山区竣工备案第 17 页，240 至 242 行](https://www.hongshan.gov.cn/xxgk/jbxxgk/zdjsxm/xmjg/202412/P020241217531531076694.pdf#page=17)分别列出一期 1、2、3 号楼。对照[北侧教学楼与中部施工轮廓](https://livingatlas.arcgis.com/wayback/#mapCenter=114.32935,30.51002,19)及[南侧短楼](https://livingatlas.arcgis.com/wayback/#mapCenter=114.32978,30.5093,19)。北排西端进深较大，东侧退进。北排与二期之间有间隔，拆除模型中原先封到地面的连接体。按[校友会一期效果图](https://alumni.whut.edu.cn/article/12463)表现浅色大框、暖色竖向屏、玻璃门厅和成组窗格。
- 东侧两栋均为南北向大跨屋盖，长楼屋面一侧有窄带，短楼有较宽的四周退边。沿屋面可见横向分组，改用低矮浅色分缝，去掉通用教学楼的多层窗和高出屋面的重复蓝盒。[湖北日报现场报道](https://news.hubeidaily.net/pc/c_2354356.html)与[奠基记录](https://alumni.whut.edu.cn/article/12676)可核对风洞实验室及雕塑相对关系，未按推测添加楼号或实验室标牌。
- [项目监理公告](https://www.hbtba.com/pro/pro.php?id=88358502-2793-4bea-b185-a0232f285f7d)明确二期地上六层，地下一层。[中建四局二期项目图](https://4cd.cscec.com/xwzx/yxdt/202412/3837882.html)与[施工节点记录](https://4cd.cscec.com/xwzx/yxdt/202511/3912193.html)展示的是设计效果。结合俯视图的两个相向折翼，调整院落开口、上部连接、斜框玻璃、屋顶梁架和绿化。未制作地下室。幕墙分格、楼高、架空净高、屋面构造、到达点和门位为近似，不代表竣工现况。保留室外导航，撤下旧模型把“西侧”“南侧”等游戏目的地文字当作真实建筑招牌的做法。
- 同组机位的 hall、north_lab、screen、facade、courtyard、hall_roofs、lab_south 与 overview 分别检查正面、屋面和院落。游戏仅使用代码构造几何，没有打包上述影像。

## 理科楼群、梅岭和全局光照（v1.7.2）

[物理楼、力学楼与梅岭](SCIENCE.md)记录立面、连廊和上坡步道的影像依据。运行 `nanhu --survey <目录> --science` 导出 21 个机位，核对楼间通道、桥下净空及梅岭坡脚的两条路。

漫游时用 Shift+F4 切换时段，用 F8 切换天气。运行 `nanhu --survey <目录> --lighting` 依次拍摄落日、午后和晨雾下的同一组 10 个机位，最后回到落日复拍，总计 31 张。对比 `twin` 的楼体明暗和投影方向、`paving` 的石路、`screen` 的立面及 `lake` 的倒影。加 `--lite` 检查低画质。材质响应与日照参数用于近似不同光线下的观感，未测量现场的反射率或太阳方位。

运行 `nanhu --survey <目录> --weather` 可导出 40 张固定机位实机渲染图。前 36 张按清晨、正午、午后、黄昏排列，每个时段依次拍晴天、阴天、雨天，每组三张分别拍博学广场、林荫道和湖面。第 36 号图比第 34 号晚 0.12 秒，用于检查雨丝、地面积水和倒影。37、38 号图在图书馆阅览区检查遮雨，39 号图回到 00 号的晴天，检查屋顶高度图是否切回日照投影。可加 `--lite` 在另一目录复拍。

雨天使用场景上方的静态高度图判断遮挡。精细画质下，平坦铺装与湖面共用一次场景倒影，较高的台地逐渐转用天空反光。流畅画质保留近处的雨丝、湿地和近景雨圈，省去实时倒影和远层雨丝。降雨和积水为视觉模拟，并无逐滴水流或排水计算。

## 从哪里改

| 对象 | 主要位置 | 核对内容 |
| --- | --- | --- |
| 车道和过街线 | `src/campus/roads.rs` | 宽度、坡面、主轴路缘和减速带 |
| 人行道和绿带 | `src/campus/verges.rs` | 开口、横坡、树位与高度采样 |
| 草地和园路 | `src/campus/landscape.rs` | 草坡边界、路面贴合、树干避让 |
| 广场花池 | `src/campus/beds.rs` | 边石、台阶及地下入口净空 |
| 博学、宿舍、图书馆、体育区 | `src/boxue`、`src/residence`、`src/library`、`src/sports` | 建筑外形、门位、平台和导航点 |
| 走路与碰撞 | `src/traversal.rs` | 角色落脚与车辆支撑 |
| 机位与导出 | `src/survey.rs` | 保持前后对比使用相同机位 |

## 查看改动

在带图形界面的 Windows 环境从项目根目录运行。目标目录中的同名截图会被刷新。

```powershell
cargo run --locked --release -- --survey target/landscape --landscape
python tools/landscape.py target/landscape
```

用浏览器打开生成的 `校正报告/绿植与步道.html`。可平移或缩放地图、切换道路和树冠图层、查看 17 个实机机位及下载坐标表。校正页默认只显示模型，可自行选择有权使用的匹配底图或相应全景面文件，图像在本机处理。

初版按各侧路缘统计有 165 段路侧步道，累计约 7.60 公里，单独建模的主轴直道另计。普通路缘高约 15.2 厘米，主轴路缘约 14.5 厘米。这些都是模型参数。对地面高差的修正要同时检查侧视画面、步行越过路缘、快速骑行受阻和从平坡顺利通过。

需要核对特定建筑时，可将第一条命令的最后两项换为 `target/north --north`、`target/doors --doors`、`target/library --library` 或 `target/sports --sports`。

## 南湖体育场与生活区

[学校的运动场照片](https://www.whut.edu.cn/xiaoyuanwenhua/lgfw/202204/t20220408_1381138.shtml)和[健康跑报道](https://news.cnhubei.com/content/2023-05/14/content_15834876.html)用于参考跑道、球场及看台布局。围栏尺寸、生活区球场、车辆停放点及外卖架位置按游戏内道路和出入口估算，未逐处实测。

智园篮球场的深色网栏参考[场馆资料](https://huodong.com/venue/detail/ztpdgg)。模型使用约 4 米高的球场围网和 1.5 米高的跑道栏杆。围网沿既有场地外缘布置，开口和具体尺寸为游戏近似。可运行 `cargo run --release -- --survey target/campus-life --campus-life` 对照智园、慧园、体育场、图书馆及宿舍门前的视角。

## 南院建筑复核与共享单车

以[学校校园地图](https://gis.whut.edu.cn/index.shtml)和[校区命名资料](https://www.sohu.com/a/423952279_816053)核对片区及主轴关系。建筑轮廓来自 [OpenStreetMap 贡献者](https://www.openstreetmap.org/copyright)，采用 [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/)。以现有四园 32 个宿舍参考点拟合平移、旋转和统一比例，参与拟合的点位平均偏差约 2.9 米。这个数字只描述对齐结果，不能当作独立测量的精度。保留道路净空和相邻入口，立面材质、局部尺寸与门位仍含推定。

| 对照对象 | 游戏坐标附近（X，Z） | 复核与调整 |
| --- | --- | --- |
| [智苑](https://www.openstreetmap.org/way/240371250)、[慧苑](https://www.openstreetmap.org/way/1518721472)、[越苑](https://www.openstreetmap.org/way/850367639) | （−357，−81）、（−462，129）、（432，9） | 调整食堂宽深、侧窗和设备层。越苑采用内收的主矩形以保留门前通道。 |
| [学生公寓附楼](https://www.openstreetmap.org/way/240747675)、[服务楼](https://www.openstreetmap.org/way/240747676) | （−578，−221）、（−497，−233） | 按外缘折角补两端短翼，名称与楼层缺少相同年份的校方确证，保持无名。 |
| [数学与统计楼](https://www.openstreetmap.org/way/240451884)、[原理学院办公楼](https://www.openstreetmap.org/way/240451925) | （195，−55）、（215，−89） | 区分支路南北的楼体与门牌。办公楼北侧按三段退台拟合，目的地 ID 保持不变。 |
| [南湖游泳馆](https://www.openstreetmap.org/way/1028365832) | （−167，640） | 与原航拍的（−164，641）接近，南移并延长两座连桥。场馆关系可对照[武汉市体育局介绍](https://tyj.wuhan.gov.cn/zwgk_47/fdzdgknr/tjxx/cgtj/202004/t20200429_1187583.html)。 |

共享车辆参考[国内黄色共享单车](https://www.citynewsservice.cn/articles/shanghaidaily/news/shared-bicycles-without-physical-locks-hit-city-streets-pm95e7qk)、[蓝白单车](https://www.cbinsights.com/research/report/micromobility-revolution/)和[校园电动车出行介绍](https://www.sohu.com/a/804375060_121123529)。车架、锁、前篮和轮组均以程序建模，车牌图形不含扫码链接。

## 校园共享电动车与停放点

[湖北日报的武理现场照片](https://news.hubeidaily.net/pc/c_5536645.html)展示了浅灰蓝外壳、橙色踏板和挡腿内衬、开孔前篮、灰色坐垫、包轮挡泥板和蓝色尾牌。照片中有西院场景，只用来核对车型与成排停放方式。[新生出行指南](https://www.sohu.com/a/1075588937_121123529)使用“小塔”名称，[跨校区路线图](https://www.sohu.com/a/804375060_121123529)说明南湖与鉴湖的通行方向。[学生问卷](https://colleges.chat/universities/wu-han-li-gong-da-xue/)提到宿舍早高峰缺车。游戏中的标牌编号为虚构，车辆由程序建模。

未取得南湖运营方的电子围栏或分时库存。41 处停放点按校内道路、楼门、过街线和送餐支路拟合。博学主楼一排 26 辆，图书馆南侧分三处，越园三、四舍附近留出送餐通道。全图 385 辆电动车、115 辆脚踏车为固定场景估算，不代表实际投放统计。

车位表在 `src/life/parking.rs`。每行依次为中心 X、Z、朝向弧度、车位数、两端脚踏车总数和空位掩码。相邻车位相隔 0.8 米。最低位对应第一个车位，置位表示留空。地图、地面标线、车辆显示、选择和归还读取同一行记录。运行 `cargo run --release -- --survey target/campus-life --campus-life`，查看 `tower-side`、`tower-front`、`rear`、`fleet`、`library-bays`、`dorm-bays` 与 `gate-bays`。校正时先记录实拍方向、路口与楼门，避免仅凭校区名称推断点位。

## v1.6.0 的教学区与东南角

以[武汉理工大学校园地图](https://gis.whut.edu.cn/index.shtml)核对楼名、道路和院落方向，结合校教育发展基金会对[伯乐山与理科楼群](https://edf.whut.edu.cn/jjh/category_article/1318/51)、[立心楼](https://edf.whut.edu.cn/jjh/category_article/1318/46)的介绍。对照[图书馆设计资料](https://www.gooood.cn/library-of-south-lake-campus-of-wuhan-university-of-technology-china-by-architectural-design-and-research-institute-of-scut.htm?lang=en_US)保留图书馆主体与台基位置。校图、照片和图纸仅供核对，不随游戏分发。

下表用前述 32 点配准，将同一组 © [OpenStreetMap 贡献者](https://www.openstreetmap.org/copyright)的轮廓变换到游戏平面。轮廓数据遵循 [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/)。每组先合并楼翼，再计算与参考多边形交集面积占并集的比例。未计檐口、悬空连桥、碰撞余量和门前雨棚。参考轮廓也参与建模，数值只用于比较两版平面，不能说明现场定位精度、楼高或外观还原率。

| 参考轮廓 | v1.5.9 | v1.6.0 | 处理 |
| --- | ---: | ---: | --- |
| [物理楼](https://www.openstreetmap.org/way/240451890) | 18.3% | 95.9% | 南排东端加深，入口朝北 |
| [力学楼](https://www.openstreetmap.org/way/240451885) | 2.1% | 96.1% | 北排退台，院路中心移到 Z=6，桥下通行 |
| [数学与统计楼](https://www.openstreetmap.org/way/240451884) | 31.1% | 77.9% | 去掉西侧重复楼体，保留步道与树带 |
| [原理学院办公楼](https://www.openstreetmap.org/way/240451925) | 97.1% | 97.1% | 作为对照，维持三段北墙，补充立面 |
| [资环](https://www.openstreetmap.org/way/1103980861) | 55.2% | 98.3% | 北翼折角、西院、连接段 |
| [化学化工与生命科学](https://www.openstreetmap.org/way/850367634) | 62.1% | 97.8% | 双长翼与东端回折 |
| [东侧 F3](https://www.openstreetmap.org/way/240451893) | 77.5% | 95.1% | 参考图标作化学楼，沿用玩家反馈的“物力学院”，楼名有歧义 |
| [立心楼](https://www.openstreetmap.org/way/850367637) | 84.9% | 88.0% | 转折院落与突出的玻璃楼梯间 |
| [洪山科创大厦](https://www.openstreetmap.org/way/1518721471) | 60.2% | 96.3% | 校园东南端独立楼群，地图以灰色标出 |

[教育超市](https://www.openstreetmap.org/way/257049624)沿智园弯道布置，保留宿舍通道。管理学院入口、屋顶格栅和各类建筑的立面分格、材料、设备、绿化均为近似复原。

[科技孵化楼三期项目资料，第 70 页](https://www.governbond.org.cn/uploadFiles/42/attachFiles/202112/00389de7-94fd-49d0-9985-b7f269bdc263.pdf#page=70)列有四层裙房、上部二十层塔楼与五栋六层宿舍。结合[洪山区竣工备案](https://www.hongshan.gov.cn/xxgk/jbxxgk/zdjsxm/xmjg/202305/P020231229543230338950.pdf#page=1)和校图的五栋排列，推定卓园 1 至 5 舍为这组宿舍，未得逐栋编号对照。塔楼主体高度暂取[楼盘照片及平面资料](https://www.wh.ztx0755.com/xiezilou/1-1472.html)的 96.6 米，层数采用项目资料。

施工区参考[宿舍一期两栋](https://www.hbbidcloud.cn/shengbenji/jyxx/004002/004002001/20250908/fb8d5b06-2841-4eca-a15f-da247d11e7e6.html)、[二期四栋](https://www.hbtba.com/pro/pro.php?id=e46b422a-38ec-439c-a840-5ed036a09893)和[食堂封顶照片](https://www.zgjtb.com/zhitong/2026-11/09/content_544078.html)。食堂按四层、24 米表现。围网、宿舍层数、各栋进度及塔吊位置按照片推定，不作为实时施工或入住信息。

运行 `cargo run --locked --release -- --survey target/architecture --architecture` 导出 20 个视角。先看 `science-pair`、`science-court` 和 `li-gong` 的楼间通行，再核对 `college-east`、`arts-entry`、`environment` 的转角与门牌，最后用 `site`、`southeast`、`tower-se` 和 `tower-gate` 检查天际线、施工区与裙房。场景坐标来自 `src/central.rs`、`src/buildings.rs` 和 `src/buildings/`，楼门与到达点见 `src/zhiyuan.rs`。

## 南湖景石与环岛的影像依据

以下位置为游戏平面坐标（X，Z），单位约为米。照片与图示支持物件识别和相对位置。尺寸、折面、材质和种植高度均为视觉估计，不具备测量精度。

| 实机机位 | 影像依据 | 复原范围和限制 |
| --- | --- | --- |
| school、rock、arch、porch | [管理学院简介](http://som.whut.edu.cn/xygk/xyjj/)的[正面全景](http://som.whut.edu.cn/xygk/xyjj/202403/W020241127475219817545.jpg)、[首页近照](http://som.whut.edu.cn/dbfg/202411/W020241129628655032386.jpg)和[学院扫雪记录](http://som.whut.edu.cn/xyxw/202612/t20261217_1442139.shtml) | 面向南入口，左为浅暖色中英院名石，右为彩虹形“新时代 新管理”。按门厅宽度与铺地估算中心（−187，68）与（−157，68）。楼名用金色分字，保留门廊圆柱、横屏和台阶。屏幕内容会变化，未照抄临时标语，未重绘校徽。 |
| island、north、small、west | [学校一张图](https://gis.whut.edu.cn/index.shtml)南湖校区，放大北门至博学东楼一线，再看博学西楼西端。[全景校园](https://crazyurus.github.io/street-view/)选南湖校区南院的卫星视图核对外围 | 北门（359，−323）为花瓣形外缘和多圈绿篱。东侧（254，−213）为小型黄绿色花坛。西侧（−250，−217）为草坪、单株树和外围绿带。花瓣数、叶色和中心花色按地图图示近似，不推断物种或常年花期。体育场附近的小环岛没有足够细节，保留原状。 |
| lake、shore | [学校云上校园](https://www.720yun.com/vr/084jOptOsw7)选择“龙韵湖”，看题名石左右的弧形临水栏柱、双链和铺地。对照一张图梅岭路南侧与卫星图中将军桥以东第一个圆形临水平台 | 在已有平台（104，−380.4）靠水一侧补立石、黑色底座与红色竖题，移除该平台旧的装饰鲸形图。按全景中可辨的年月处理，捐赠铭文未逐字抄录。平台依据岸线和步道形态推定。[另一个地图标记](https://www.openstreetmap.org/node/2742035036)的名称与位置均有出入，未直接采用其坐标。 |
| rise、civil | [校友会奠基报道](https://alumni.whut.edu.cn/article/12676)明确工科综合实训中心风洞室西侧。[学校揭牌报道及照片](https://news.whut.edu.cn/zhxw/202501/t20250102_1317489.shtml)明确 21 根玻璃扁柱与金属飘带。[土建学院校友活动](https://alumni.whut.edu.cn/article/12463)确认一期对应土建新楼 | “攀升”布置在土建片区南侧实验楼西边空地（164，263）。具体楼间偏距、朝向、扁柱曲线及底座半径待实测。玻璃以反光材质表现，保留题名牌，未加入揭牌红绸或盆花。 |

Windows 运行 `nanhu.exe --survey target/landscapes --landscapes` 导出上述 12 个相同机位。可从理工大道北侧沿中线走到管理学院台阶，再向左右绕行核对车体与景石的接触。沿北门行驶到博学东楼，再到西楼检查三座环岛。小地图沿用对应道路和绿岛边线。景观几何和题字由代码生成，照片仅用于核对，没有打包进游戏。

## 大创园地形与湖岸复核

v1.6.3 修订上节的体育场环岛、题名石和“攀升”位置。下表中的 X、Z 是游戏平面坐标，正 X 向校图右侧，正 Z 向下。影像库列出的是发布批次，各区域的拍摄日期可能不同。透视图只用于辨认外形和相邻关系，没有从单幅影像推算绝对海拔。

| 地点和实机视角 | 能确认的关系 | 模型采用的估计及待核项 |
| --- | --- | --- |
| 立心楼、大创路、园名墙（studio、garden、inner） | [校园全景](https://www.720yun.com/vr/084jOptOsw7)选大创园，向园名墙两侧看草坡、横向带窗、柱线和庭院。[校图](https://gis.whut.edu.cn/index.shtml)及[历年俯视影像](https://livingatlas.arcgis.com/wayback/#mapCenter=114.33247,30.51255,19)对照 2022-06-08 批次的楼间绿地与转弯处。 | 采用沿街低、入园升高的连续地形。低区和内侧平台比路面约高 1.26、2.68 个游戏单位。这是用于表现坡向的模型参数，实际标高、坡度、树数与照明布置待测。用弧形绿地和小径替换缺乏依据的装饰。 |
| 立德、立功、立言、立行（southwing、approach、northwing、row、terraces） | 同一全景可见浅色长墙的错列窄窗、相邻楼深色玻璃和红褐色竖向遮阳构件。对照[校园骑行](https://www.bilibili.com/video/BV1A64y167Uo/?t=253)沿路绿地。 | 按楼翼设地坪，门前坡道与路缘相接。窗格数量、遮阳深度和枝路曲率按比例简化。[基金会项目介绍](https://edf.whut.edu.cn/jjh/category_article/1318/46)不证明艺术设施已经落地，未据此增加作品。 |
| 南湖体育场、慧园球场（stad、turn） | [校图](https://gis.whut.edu.cn/index.shtml)放大体育场西北角，可见浅底环形分段纹，中央圆盘直径约为外圈的 45%。[俯视影像](https://livingatlas.arcgis.com/wayback/#mapCenter=114.32268,30.509,19)与[经纬网全景校园](https://crazyurus.github.io/street-view/)卫星视图辅助确认路口。 | 保留中心（−426，416）及外半径 14，内半径由 3.1 调至 6.35。按校图近似配色与分圈，未确认每块铺砖。没有添加未经证实的树或雕像。 |
| 龙韵湖东臂、梅岭公园（tip、lookout、lake、shore） | [全景](https://www.720yun.com/vr/084jOptOsw7)选龙韵湖，题名石两侧均能沿岸通行。对比[历史影像](https://livingatlas.arcgis.com/wayback/#mapCenter=114.331057,30.5146907,19)的 2014-12-03、2016-12-20 批次，靠将军桥的圆台只有一处连接。© [OpenStreetMap 贡献者](https://www.openstreetmap.org/copyright)的[石刻点](https://www.openstreetmap.org/node/2742035036)名称首字有异，坐标投影约（238，−362），只作交叉核对。 | 调整东岸弯折和坡脚，保留原观景台。将石座移至约（232，−364），东西两端留出步道。对齐校内道路后与地图标记仍有约 6 个游戏单位偏差。石座朝向、沿水台阶和岸线曲率待实测。 |
| 工科综合实训中心、土建楼（ribbon、lab、rise、civil） | [奠基报道](https://alumni.whut.edu.cn/article/12676)明确“风洞室西侧”。[揭牌现场](https://alumni.whut.edu.cn/article/12947)可见扁柱、飘带和底座。对照[俯视影像](https://livingatlas.arcgis.com/wayback/#mapCenter=114.32902,30.50930,19)的 2026-04-30 批次，短楼西侧可辨小圆形地物，其他批次有施工状态。 | 以短楼西墙与楼心为参照，模型从（164，263）移至（159，257），保留 21 根扁柱。圆形地物仅是候选，单凭俯视图无法确认身份，离墙距离、铭牌朝向和基座尺寸均待核。 |
| 其他建筑周边 | 对照[校园漫游](https://www.bilibili.com/video/BV1nt411j7iV/?t=884)约 14:44 的图书馆门廊及 17:28 的体育片区。[步行视频](https://www.bilibili.com/video/BV1bh411H7AT/?t=151)约 02:31 的大台阶处可见心至楼标识，和立心楼分开处理。管理学院见上节正面照片。 | 校图复查博学楼群、理化及资环片区的道路关系。现有资料无法逐一确定树下陈设、各栋背面及挡土墙标高，本轮保留已有模型。旧视频不用于确认今天的临时设施。 |

Windows 运行 `nanhu.exe --survey target/terraces --terraces` 可导出 14 个固定视角。另用 `--landscapes` 检查题名石与雕塑近景。实测路线可从大创路沿园名墙两侧上坡，再从体育场西北绕岛一圈，最后沿湖北岸走到梅岭公园。测试同时覆盖五楼快速到达、跨坡路面与接地高度、东岸通路及涉水边界。图片和视频只用来核对，未将原素材编入游戏。

## 楼群地形与背街复核

[逐栋记录与实拍索引](COURTS.md)列出 32 栋宿舍、教学与公共建筑、食堂及入口的 75 个复核机位。本次补录博学东楼东南侧园路、数学与统计楼转角、慧园南段与三座食堂。台阶走向和绿化范围参考公开画面，级数、坡高、建模尺寸和被树遮挡的部分仍需现场数据。输入 `nanhu.exe --survey target/courts --courts` 可复现取景。

### 智园、慧园与文荟西门补记

v1.6.6 调整智苑食堂西边界、二楼入口和文荟西门对位，补充智园球场两侧园路与西门下沉段。慧园新增西侧九片网球场、重排南侧球场，田径场外网与主体育场内圈栏杆分开处理。此前的生活区围栏尺寸记录和模型坐标以[本轮复核](WENXI.md)为准。

### 智苑外廊、网球场西口与智园东弧

v1.6.7 的[影像复核](WENXI.md)修订了外梯起点、折返方向和网球场共用边界。运行 `--survey <目录> --courts`，在 132 个机位中对照 `hall-street-west`、`stair`、`hall-riser`、`hall-turn`、`upper` 检查外廊入口和平台。用 `court-walk`、`arc-east` 对照智园南侧和东侧，`hui-line`、`blue-lane`、`north-run` 分别从网球场入口、跑道西侧和北侧检查网柱、矮基和开口。

### 智园东弧和两处球场外通道

v1.6.8 的 `--survey <目录> --courts` 共 139 个机位。新增 `east-traces`、`east-lawn`、`ring-link` 用于检查弧形铺装、东侧留白和西南支路。对照 `hui-roof`、`hui-lane` 检查北侧建筑凹角、路与围网的交接，`hall-bays`、`hall-sill` 检查三组入口和廊前两级台阶。见[按侧记录的依据和存疑处](WENXI.md)。

### 慧园场边门与智苑梯侧

v1.6.9 的 `--survey <目录> --courts` 共 146 个机位。[本次核对记录](WENXI.md)说明历史门位、当前游戏通路和仍需连续镜头的部分。用 `hui-piers`、`hui-bars`、`hui-north-link` 分别从门外、场内和上方核对通道，`hui-drain` 查看相邻围网脚的排水带。`hall-entry-wall`、`hall-backlook` 和 `hall-second` 对照楼梯入口、回望和折返后的上行段。

基于 v1.7.0 的[后续复核](WENXI.md)将球场机位增至 152 个。用 `arc-trace` 观察东弧上的浅斑和细带，`zhi-lights`、`zhi-drains` 看智园场间灯杆和格栅，`hui-return`、`hui-cross` 检查慧园南侧围网错台和横穿路线，`hall-corner` 检查智苑外梯街角窗带。

### 博学楼群与数统楼转角

在 `--survey <目录> --boxue` 后加 `--details` 可单独输出 33 个机位，不影响原有全景。[楼群复核记录](BOXUE.md)列出照片、视频时间点、影像估值和未证实部分。用 `wut-front`、`wut-square`、`wut-return` 复查主楼前草坪的 I ♥ WUT，`main-arc` 核对遮阳片，`north-steps` 查看平台高差，`east-entry` 检查门柱与路桩，`west-end` 看柱后折返梯，`math-corner` 看数统楼转角。

## 南湖校门复核

[三座校门的实景与测量边界](GATES.md)记录雄楚门、文荟东门和文荟西门的不同结构。运行 `nanhu --survey <目录> --boxue --gates` 输出 22 个机位。保留原有 18 个机位，新增 `east-lettering`、`east-tower`、`west-lettering`、`west-junction`，分别核对两行金字、街对面方楼、南侧校名墙及岔口。用 `west-cut` 检查上方横架与两条地面路的关系。

## v1.7.1 基线后的智园实景复查

`nanhu --survey <目录> --courts` 现输出 155 个机位。新增 `park-crossing`、`park-benches`、`hall-glazing`，查看石板与人行道衔接、弧线内侧矮凳以及梯间两段斜栏。沿 `hall-street`、`hall-bays`、`stair`、`hall-turn`、`hall-second`、`upper` 复查北廊和楼上动线。另用 `hall-nw`、`hall-street-west` 区分西侧开口、转角及外梯。证据和估计范围见[智园复核](WENXI.md)。
