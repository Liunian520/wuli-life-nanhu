# 南湖楼群逐栋复核 · v1.6.4

这里区分画面能看到的东西、模型做出的取舍和仍缺的依据。楼号按游戏地点索引，方位按游戏地图上北下南。旧片中的“南六”等称呼用于辨认行走顺序。不同年份的照片不能证明今天每扇窗、每台空调和每棵树的位置。

## 复核方法

- 用[学校地图](https://gis.whut.edu.cn/index.shtml)、[全景](https://www.720yun.com/vr/084jOptOsw7)与俯视图交叉辨认楼体、道路、开口和绿带。表中俯视链接指向对应区域，打开后选择 Esri World Imagery Wayback 的 2026-04-30 发布批次。批次日期不等于拍摄日期。树冠、阴影和屋顶偏移不能用作高程测量。
- [北门入校步行](https://www.bilibili.com/video/BV1nt411j7iV/?t=216)沿博学东楼一带到园路，04:32 看分流台阶，04:50 看深浅铺装，06:28 与园内雕塑互证。接着 07:07 至 09:00 对照办公楼、数统楼和沿街绿化。09:00 的挡边只能确认形式，无法锁定两端，未照推整段墙高。没有可靠读数的背坡、墙高、后门、管线和被遮挡的踏步保持待核，保留的原模型也不代表已实测。
- [学生导览](https://www.bilibili.com/video/BV1si4y1u7VN/?t=149)对照慧园南段、体育场和智苑方向。[沿路视频](https://www.bilibili.com/video/BV1bh411H7AT/?t=69)从立德楼方向看越苑食堂沿街面。两段镜头无法覆盖所有宿舍背墙。只记录能辨认的共性，屋顶格网按明暗与分段建模，不指定设备用途。
- 校园街区的原有定位依据和 © [OpenStreetMap 贡献者](https://www.openstreetmap.org/copyright)署名见[校正记录](SURVEY.md)。本次只记录观察结论、外链与自制模型。视频、照片和图瓦均未收进发行包。

运行 `nanhu.exe --survey target/courts --courts` 输出 75 个固定视角。含 32 栋宿舍、21 个教学及公共建筑视角、4 个餐饮点和 18 处局部。局部机位可能与楼栋重复。表中编号对应 PNG 文件名，空白处和树下不能据此判断校内不存在设施。


## 重点细节

| 机位 | 地点 | 影像或图面线索 | 处理与局限 | 参考 |
| --- | --- | --- | --- | --- |
| stairs | 博学东楼东南侧上坡口 | 环岛西南方向园路可见左右台阶夹着石座，上方另有平台与分段踏步。 | 补双侧登阶、矮挡边、景石和修剪灌木。此段视频看不清题字，后续用[正面照片和街景](SCIENCE.md#伯乐山与东楼转盘)补上“伯乐山”三字，未转录小字。 | [俯视 B5](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3304821,30.5131285,19) · [步行 04:32](https://www.bilibili.com/video/BV1nt411j7iV/?t=272) |
| slope | 从坡顶回看环岛 | 坡内有浅色收边、深色石路，草坡在两侧接入。 | 接回原园路。三段共 17 级和约 2.5 米高差是模型参数。 | [俯视 B5](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3304821,30.5131285,19) · [步行 04:32](https://www.bilibili.com/video/BV1nt411j7iV/?t=272) |
| east-bank | 数统楼转角 | 实拍可见浅色立柱、竖排楼名、暗栏及绕转角的浅台阶。 | 补折返平台，四级约 0.56 米按画面估算，楼名按校园标注补全。 | [俯视 S1](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3300509,30.5120088,19) · [步行 08:00](https://www.bilibili.com/video/BV1nt411j7iV/?t=480) |
| side | 越苑沿街上层 | 上层栏杆在外墙前，横向出檐连到端部。 | 将顶层西墙内退，调整浅檐和栏杆。退距为估值。 | [俯视 Y3](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3321856,30.5110561,19) · [沿街 01:15](https://www.bilibili.com/video/BV1bh411H7AT/?t=75) |
| canteen-west | 越苑沿街下层 | 西面沿街一层深色窗带，二层窄竖窗与红褐色凹段相接。 | 调整开窗比例、端框、铺地与分段绿化。窗数、树位为示意。 | [俯视 Y3](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3321856,30.5110561,19) · [沿街 01:15](https://www.bilibili.com/video/BV1bh411H7AT/?t=75) |
| air | 慧园南段楼间 | 实拍可分辨大小窗、黄褐色窗间墙、外机和泄水管。 | 仅在慧园 4 至 6 舍非阳台侧应用，无法核实每间外机数量。 | [俯视 H2](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3222206,30.5098486,19) · [学生导览 02:29](https://www.bilibili.com/video/BV1si4y1u7VN/?t=149) |
| back | 慧园山墙与背面 | 端墙底部深色、上部浅色，路旁有修剪过的灌木。 | 保留山墙错口，按路侧间隙补植，树种未定。 | [俯视 H2](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3222206,30.5098486,19) · [学生导览 02:29](https://www.bilibili.com/video/BV1si4y1u7VN/?t=149) |
| lane | 慧园弯道 | 沿路树冠遮蔽部分山墙，下方可见连续骑行空间。 | 限制树干与行人到达线的间距，树冠下标高待测。 | [俯视 H2](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3222206,30.5098486,19) · [学生导览 02:29](https://www.bilibili.com/video/BV1si4y1u7VN/?t=149) |

## 教学楼及公共建筑

| 机位 | 地点 | 影像或图面线索 | 处理与局限 | 参考 |
| --- | --- | --- | --- | --- |
| west | 博学西楼 | 复看北侧折线、内庭与道路间的窄带。 | 保留原轮廓。阴影下的后门、落差和管线待核。 | [俯视 B2](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3269535,30.5141597,19) |
| main | 博学主楼 | 车行视频能辅助辨认楼前乔木与铺地，俯视图可区分内庭和连廊。 | 沿用前场和后侧连接关系，无法推定背墙高度。 | [俯视 B1](https://livingatlas.arcgis.com/wayback/#mapCenter=114.328349,30.5139063,19) · [沿途 03:23](https://www.bilibili.com/video/BV1bh411H7AT/?t=203) |
| north | 博学北楼 | 湖侧弧线与桥头之间有道路，不能把屋顶投影当成步道边线。 | 保留现有弧墙、桥及近水边线。背侧台阶待核。 | [俯视 B4](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3285201,30.5146394,19) |
| east | 博学东楼 | 东立面外为树带和临路空间，环岛旁上坡入口位于楼体以南。 | 调整园路，未把上坡台阶贴在教学楼墙边。 | [俯视 B3](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3297567,30.51366,19) · [步行 04:32](https://www.bilibili.com/video/BV1nt411j7iV/?t=272) |
| library | 南湖图书馆 | 门廊与台阶可见。后侧有独立广场和出入口。 | 保留原楼梯、无障碍路径与北侧门廊，不由正面推断背侧标高。 | [俯视 C3](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3277213,30.5116718,19) · [图书馆 14:44](https://www.bilibili.com/video/BV1nt411j7iV/?t=884) |
| management | 管理学院 | 复核北翼退台及庭院开口，树冠遮住部分墙脚。 | 保留现有楼翼与前场景石，背面挡墙证据不足。 | [俯视 C1](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3260712,30.5121536,19) |
| math | 数学与统计楼 | 楼后与原理学院办公楼之间为东西向通道，东边临转角入口。 | 沿后侧已有路缘分段种植，楼外转角增加可走踏步。 | [俯视 S1](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3300509,30.5120088,19) · [步行 08:00](https://www.bilibili.com/video/BV1nt411j7iV/?t=480) |
| office | 原理学院办公楼 | 南侧绿化邻近服务路，北侧楼身轮廓有错退。 | 保留北侧错退，在南侧分段加绿篱，避让入口。 | [俯视 S1](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3300509,30.5120088,19) · [步行 07:07](https://www.bilibili.com/video/BV1nt411j7iV/?t=427) |
| physics | 物理楼 | 南侧楼翼进深不同，外缘呈两段树带。 | 按两翼调整种植边线及矮石沿。镜头中的高墙端点不能精确落图。 | [俯视 S1](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3300509,30.5120088,19) · [路边绿化 09:00](https://www.bilibili.com/video/BV1nt411j7iV/?t=540) |
| mechanics | 力学楼 | 南侧与物理楼共用院路，院内有树冠，连廊下需通行。 | 补院路外缘种植，保留净宽和连廊，未改后门。 | [俯视 S1](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3300509,30.5120088,19) |
| beds | 物理楼南侧路缘 | 连续树带与建筑外缘有间隔，录像中可见浅色挡边与绿篱。 | 按低花池模拟高差。没有可靠依据将高挡墙延伸到整条道路。 | [俯视 S1](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3300509,30.5120088,19) · [路边绿化 09:00](https://www.bilibili.com/video/BV1nt411j7iV/?t=540) |
| patio | 物理楼与力学楼内院 | 俯视可辨横向道路与跨院连廊。 | 保留通道与桥下空间。树冠下的设施暂缺依据。 | [俯视 S1](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3300509,30.5120088,19) |
| resources | 资环学院 | 检查北侧路口、侧翼围合范围和与园路的间隔。 | 后墙与路边之间具体落差不明，保留现有地坪。 | [俯视 S2](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3313254,30.5124202,19) |
| chem | 化工学院 | 核对北侧横路与南侧绿化空隙。 | 未确认坡脚及卸货口位置，保留既有外廓。 | [俯视 S2](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3313254,30.5124202,19) |
| physical | 物力学院 | 复看东侧沿路开口，按公开校图区分物理楼和力学楼。 | 背侧台阶和挡土构造待核，不移植其他楼的入口。 | [俯视 S2](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3313254,30.5124202,19) · [俯视 Y3](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3321856,30.5110561,19) |
| lixin | 立心楼 · 艺设 | 全景与俯视图交叉核对沿街坡面、台地与侧翼关系。 | 沿用已有坡面。心至楼的大台阶不用于此楼。 | [俯视 P1](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3326216,30.5124692,19) · [南湖全景](https://www.720yun.com/vr/084jOptOsw7) |
| lide | 立德楼 | 南侧横路将其与越苑分隔，可见院落一侧退距。 | 保留现有坡地和通道，未将越苑端墙归入此楼。 | [俯视 P2](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3325691,30.5118348,19) · [南湖全景](https://www.720yun.com/vr/084jOptOsw7) · [沿街 01:15](https://www.bilibili.com/video/BV1bh411H7AT/?t=75) |
| ligong | 立功楼 | 复查西侧入口和后翼与外圈道路的间距。 | 保留既有平台，后翼台阶级数未确认。 | [俯视 P2](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3325691,30.5118348,19) · [南湖全景](https://www.720yun.com/vr/084jOptOsw7) |
| liyan | 立言楼 | 庭院一侧可见竖向构件，背面近路。 | 沿用分格与绿地。背后管道走向待核。 | [俯视 P1](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3326216,30.5124692,19) · [南湖全景](https://www.720yun.com/vr/084jOptOsw7) |
| lixing | 立行楼 | 复看楼间步道和西侧庭院开口。 | 保留地形与遮阳构件。树下矮墙长度待核。 | [俯视 P1](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3326216,30.5124692,19) · [南湖全景](https://www.720yun.com/vr/084jOptOsw7) |
| civil | 土建楼 | 西侧与南侧朝向不同，车道、入口与楼间空隙分开比对。 | 保持两处到达点。后场无清晰侧视证据。 | [俯视 C2](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3292643,30.5099124,19) |
| longlab | 工科实验楼长楼 | 核对长楼与土建楼之间的南北向道路。 | 保留东端到达点，装卸踏步待核。 | [俯视 C2](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3292643,30.5099124,19) |
| shortlab | 工科实验楼短楼 | 对照风洞室西侧与雕塑位置，检查南侧车行空间。 | 保留原基座与建筑间隔，后墙高度待测。 | [俯视 C4](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3295324,30.5093323,19) · [校友会现场](https://alumni.whut.edu.cn/article/12676) |

## 食堂及前场

| 机位 | 地点 | 影像或图面线索 | 处理与局限 | 参考 |
| --- | --- | --- | --- | --- |
| zhi-hall | 智苑食堂 | 深色平顶上有狭长浅带，南缘有浅色突出物。 | 调整屋面及条形起伏，南侧突出物按体块近似。具体用途未确认。 | [俯视 Z3](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3246403,30.5129832,19) · [操场方向 04:08](https://www.bilibili.com/video/BV1si4y1u7VN/?t=248) |
| hall-z | 智苑南侧 | 从操场方向可辨低层楼体，东侧与智园 12 舍有绿化间隔。 | 保留两层与可进入的餐厅，补东侧树带，门槛标高待测。 | [俯视 Z3](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3246403,30.5129832,19) · [操场方向 04:08](https://www.bilibili.com/video/BV1si4y1u7VN/?t=248) |
| hui-hall | 慧苑食堂 | 浅色屋面与南侧硬质铺地相接，前场有方形绿地。 | 调整屋面和铺地，绿地略向西让开玩家入口，边长近似。 | [俯视 H1](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3227503,30.5112085,19) |
| hall-h | 慧苑南广场 | 俯视可见食堂与一舍之间的场地边界。 | 补低石沿与草地。未将广场暗影解释成多级台阶。 | [俯视 H1](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3227503,30.5112085,19) |
| yue-hall | 越苑食堂 | 沿大创路能看到多层外廊和深色落地窗，背侧有屋面设备区。 | 重做西立面和沿街绿地，东侧后勤门与设备功能未确认。 | [俯视 Y3](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3321856,30.5110561,19) · [沿街 01:15](https://www.bilibili.com/video/BV1bh411H7AT/?t=75) |
| canteen-north | 越苑北端 | 北面临横路，转角可对照长檐与屋面。 | 保留横路和北侧间距，后勤坡道尚无正面资料。 | [俯视 Y3](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3321856,30.5110561,19) · [沿街 01:15](https://www.bilibili.com/video/BV1bh411H7AT/?t=75) |
| a1 | 智园餐厅与驿站共用楼 | 智苑南侧独立的浅顶建筑，与食堂之间有巷道。 | 保留共用外壳与两处入口，不按独立大食堂重建。 | [俯视 Z3](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3246403,30.5129832,19) |

## 楼间与周边

| 机位 | 地点 | 影像或图面线索 | 处理与局限 | 参考 |
| --- | --- | --- | --- | --- |
| z-court | 智园联院 | 横向错位的楼体间有成片树冠，院门一侧较开敞。 | 增加楼间树行，院门前留空。 | [俯视 Z1](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3231697,30.5142794,19) |
| red | 智园红白楼群 | 影像里能看到红白分格及暗色竖向楼梯间。 | 按楼群对照。画面不能判定具体楼号，不据此变更入口。 | [俯视 Z1](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3231697,30.5142794,19) · [沿途 03:23](https://www.bilibili.com/video/BV1bh411H7AT/?t=203) |
| trees | 越园北侧巷道 | 窄带乔木与开敞联院交替。 | 调整林带间距，保持原通道。 | [俯视 Y2](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3303265,30.5085038,19) |
| roof | 卓园屋顶 | 两列深色阵列与浅色端部能分辨。 | 补边框、纵横分格与支承轮廓，未判定设备功能。 | [俯视 T1](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3300519,30.5071452,19) |
| south | 体育场北面 | 导览片前段能看到入口附近栏杆与层叠绿化。 | 保留现有场地边界。该段未用于推断其他楼的台阶。 | [导览 01:45](https://www.bilibili.com/video/BV1si4y1u7VN/?t=105) |

## 智园

| 机位 | 地点 | 影像或图面线索 | 处理与局限 | 参考 |
| --- | --- | --- | --- | --- |
| d01 | 智园1舍 | 北缘树带和斜向板楼 | 调整屋面色调，留开南侧到达线。 | [俯视 Z1](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3231697,30.5142794,19) |
| d02 | 智园2舍 | 一、二舍之间窄绿带 | 补沿楼向的树行，保留与三舍的院门。 | [俯视 Z1](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3231697,30.5142794,19) |
| d03 | 智园3舍 | 与二舍共院，西端外轮廓有错位 | 检查院门前通道，四舍一侧加树行。 | [俯视 Z1](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3231697,30.5142794,19) |
| d04 | 智园4舍 | 北侧窄巷与南侧院落宽度不同 | 调整北侧树行。西端台阶待核。 | [俯视 Z1](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3231697,30.5142794,19) |
| d05 | 智园5舍 | 楼间树冠在东端留有开口 | 保持联院通道，调整六舍一侧绿化。 | [俯视 Z2](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3236849,30.5128929,19) |
| d06 | 智园6舍 | 与五舍之间绿化，与七舍之间有院门 | 补北侧树带，未改联院门槛。 | [俯视 Z2](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3236849,30.5128929,19) |
| d07 | 智园7舍 | 靠近南端路口，沿楼长向有开敞空间 | 保持转角视距，后墙高差待核。 | [俯视 Z2](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3236849,30.5128929,19) |
| d08 | 智园8舍 | 北侧边路与八舍长边近似平行 | 检查西侧树带及深色屋面，不推断树下后门。 | [俯视 Z1](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3231697,30.5142794,19) |
| d09 | 智园9舍 | 屋顶有两条深色分格，北侧隔绿带临路 | 调整屋顶格栅及背街树带。 | [俯视 Z1](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3231697,30.5142794,19) |
| d10 | 智园10舍 | 与九舍错位，北侧树冠连续 | 按斜向楼身布置绿化，保留红白分格。 | [俯视 Z1](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3231697,30.5142794,19) |
| d11 | 智园11舍 | 与十舍之间有乔木，楼长较九舍短 | 调整树行与屋面，未推断后勤门位置。 | [俯视 Z1](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3231697,30.5142794,19) |
| d39 | 智园12舍 | 东西向两翼与西侧连接体围合，邻近智苑 | 保留原入口、台阶和坡道，检查西侧绿化净距。 | [俯视 Z3](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3246403,30.5129832,19) |
| d40 | 智园13舍 | 南北翼分开，过街步道与十二舍相对 | 保留已建南翼屋面分段及入口坡道，北翼细部待核。 | [俯视 Z3](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3246403,30.5129832,19) |
| d42 | 智园14舍 | 餐厅南侧独立短楼顶上可辨纵长深色带 | 双列改为一列，横向分块数为估计。 | [俯视 Z3](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3246403,30.5129832,19) |

## 慧园

| 机位 | 地点 | 影像或图面线索 | 处理与局限 | 参考 |
| --- | --- | --- | --- | --- |
| d14 | 慧园1舍 | 一舍向东错出，北邻食堂南广场 | 调整屋面明暗与北侧绿化，保留端部错口。 | [俯视 H1](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3227503,30.5112085,19) |
| d15 | 慧园2舍 | 与一舍共用东侧院口，南侧树带密集 | 调整屋面色调，补与三舍间树行。 | [俯视 H1](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3227503,30.5112085,19) |
| d16 | 慧园3舍 | 北缘与二舍之间为绿带，东侧有退台 | 保持山墙错口。未照搬南段空调外机。 | [俯视 H2](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3222206,30.5098486,19) |
| d17 | 慧园4舍 | 导览可辨上浅下深、成排背窗及路侧绿化 | 调整非阳台面窗组与墙面色块，补南缘树行。 | [俯视 H2](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3222206,30.5098486,19) · [学生导览 02:29](https://www.bilibili.com/video/BV1si4y1u7VN/?t=149) |
| d18 | 慧园5舍 | 导览穿过南六、南五之间，楼背可见小窗与空调机位 | 加入不等宽窗、机架和管线，保持院门净宽。 | [俯视 H2](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3222206,30.5098486,19) · [学生导览 02:29](https://www.bilibili.com/video/BV1si4y1u7VN/?t=149) |
| d19 | 慧园6舍 | 南段可见浅色端墙、深色基座与近路绿化 | 补背窗和间隔变化的外机。院内台阶无可靠读数。 | [俯视 H2](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3222206,30.5098486,19) · [学生导览 02:29](https://www.bilibili.com/video/BV1si4y1u7VN/?t=149) |

## 越园

| 机位 | 地点 | 影像或图面线索 | 处理与局限 | 参考 |
| --- | --- | --- | --- | --- |
| d20 | 越园1舍 | 西端为院口，与二舍之间有长条庭院 | 沿用端墙、配对阳台与屋面，不推算门房后坡度。 | [俯视 Y1](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3308461,30.5099114,19) |
| d21 | 越园2舍 | 南缘和三舍之间可见连续树冠 | 调整院外乔木位置，让出西向通道。 | [俯视 Y1](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3308461,30.5099114,19) |
| d22 | 越园3舍 | 三舍长边向东伸出，北侧树多，南侧较开敞 | 检查背面绿带及东侧开口，保持通行。 | [俯视 Y1](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3308461,30.5099114,19) |
| d23 | 越园4舍 | 北向围合一段庭院，南侧隔树带临五舍 | 调整屋面与楼间树行，不新增高挡墙。 | [俯视 Y2](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3303265,30.5085038,19) |
| d24 | 越园5舍 | 北面绿化与南面硬质庭院差异明显 | 补北面绿带，院门道路保持原宽。 | [俯视 Y2](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3303265,30.5085038,19) |
| d25 | 越园6舍 | 六、七舍之间绿化带有通行缺口 | 树行避开人行线与院门，保留后场空隙。 | [俯视 Y2](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3303265,30.5085038,19) |
| d26 | 越园7舍 | 南侧临越园与卓园间道路 | 调整北侧绿化，保留南侧通道与路缘。 | [俯视 Y2](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3303265,30.5085038,19) |

## 卓园

| 机位 | 地点 | 影像或图面线索 | 处理与局限 | 参考 |
| --- | --- | --- | --- | --- |
| d27 | 卓园1舍 | 临北侧道路，屋顶有成对深色格网 | 按屋面长边增加横向分隔和边框。 | [俯视 T1](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3300519,30.5071452,19) |
| d28 | 卓园2舍 | 东西端有浅色体块，中央深色阵列与院落分离 | 补阵列收边，保留连廊。 | [俯视 T1](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3300519,30.5071452,19) |
| d29 | 卓园3舍 | 院落向西开口，东侧楼翼有连接 | 复核屋顶分格，树下台阶未确认。 | [俯视 T1](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3300519,30.5071452,19) |
| d30 | 卓园4舍 | 与南侧短楼成组，屋面有深浅变化 | 保持院门和遮棚，调整屋面格栅。 | [俯视 T2](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3297269,30.5060713,19) |
| d31 | 卓园5舍 | 南侧靠近片区端部道路，楼体短于北段 | 按自身楼长缩短阵列，后门和挡土墙待核。 | [俯视 T2](https://livingatlas.arcgis.com/wayback/#mapCenter=114.3297269,30.5060713,19) |
