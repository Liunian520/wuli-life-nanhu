"""Build the offline route atlas from a native --roads survey."""
import csv
import json
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "校正报告"
# Descriptions refer to model geometry. Key by centre so a reordered
# HUMPS table or a moved band cannot silently inherit the wrong evidence.
LANDMARKS = {
    (-395.086, 68): "智园入口 · 理工大道以北 19 米",
    (-395.946, -12): "智园支路 · 14 舍通道以北",
    (82, 110.8): "中轴东路 · 理工大道以南 24 米",
    (82, 165.6): "中轴东路 · 草坪东北段",
    (82, 397): "中轴东路 · 弯道前斑马线北侧",
    (-270, 87): "理工大道 · 西环路口西侧",
    (234, 87): "理工大道 · 越园路口西侧",
    (-80, 68): "图书馆西侧 · 理工大道以北",
    (84, 63): "图书馆东侧 · 理工大道以北 24 米",
    (-250, -43): "智园 12 舍东侧 · 支路口北",
    (-250, 26): "智园 13 舍东侧 · 门外南段",
    (254, 127): "越园 1 舍西侧 · 路口以南 40 米",
    (251.5, 570): "卓园 4 舍西侧",
    (-395.28, 50): "智园入口 · 过街线南侧",
    (-396.473, -61): "智园支路 · 智苑食堂西侧",
    (-391, -144.2): "智园 10 舍东侧 · 弯道南段",
    (-327, -110): "智苑食堂北侧 · 东西向支路",
    (-420.5, 171): "慧苑食堂东南 · 弯道北段",
    (-451.25, 283.5): "慧园 3 舍东侧",
    (-443.4, 357.2): "慧园 5 舍东侧",
    (-376, 87): "理工大道 · 智园入口以东 19 米",
    (-230, 87): "理工大道 · 西环路口东侧",
    (-101, 87): "理工大道 · 图书馆西南路口外",
    (104, 87): "理工大道 · 图书馆东南路口外",
    (-80, -192): "博学广场西侧 · 距北路口 25 米",
    (84, -192): "博学广场东侧 · 距北路口 25 米",
    (-80, -15): "图书馆西侧 · 中段",
    (84, -55): "图书馆东侧 · 北段",
    (-208, -217): "博学路 · 西环岛以东",
    (-99, -217): "博学路 · 广场西北路口西侧",
    (103, -216.553): "博学路 · 广场东北路口东侧",
    (216, -213.894): "博学路 · 东环岛以西",
    (-250, -177): "西环岛以南 40 米",
    (-250, -94): "智园 12 舍东北 · 距北路口 16 米",
    (-250, 66): "智园 13 舍东南 · 理工大道以北",
    (254, -179): "东环岛以南 34 米",
    (254, -48): "东环路 · 图书馆东北支路口以南",
    (254, 45): "东环路 · 理工大道以北 42 米",
    (254, 214): "越园 3 舍西侧",
    (254, 324): "越园 5 舍与 6 舍之间",
    (253.5, 443.6): "卓园 1 舍西侧 · 路口以南 32 米",
    (224, 412): "越园与卓园之间 · 路口以西 30 米",
    (282, 87): "理工大道 · 越园路口东侧",

}
PHOTOS = {(82, 110.8): "56889 B (2252,4188)", (82, 165.6): "56889 D (2329,4078)",
          (82, 397): "56889 D (2791,932)"}


CANDIDATES = {(84, 63): "56889 B (2326,3811) · 疑似，待核"}


DACHUANG = {
    (378.312, -154.729): "资环学院东侧",
    (379.444, -133.786): "三连带北端",
    (379.616, -130.591): "三连带中间",
    (379.789, -127.395): "三连带南端",
    (381.323, -80.764): "化工学院东侧北段",
    (381.560, -62.965): "化工学院东侧南段",
}


def build(folder):
    roads, bands, routes = [], [], {}
    with (folder / "roads.csv").open(encoding="utf8") as f:
        for kind, *cells in list(csv.reader(f))[1:]:
            x, z, xx, zz, w = map(float, cells)
            if kind == "R" and w >= 7:
                roads.append([x, z, xx, zz, w])
            if kind == "H":
                bands.append(((x + xx) / 2, (z + zz) / 2))
    with (folder / "commutes.csv").open(encoding="utf8") as f:
        for row in csv.DictReader(f):
            route = routes.setdefault(row["dorm"], {}).setdefault(row["goal"], {"path": [], "hits": []})
            pos = float(row["x"]), float(row["z"])
            distance = float(row["metres"])
            if row["kind"] == "P":
                route["path"].append([*pos, distance])
            else:
                index = int(row["band_id"])
                assert all(abs(a - b) < .001 for a, b in zip(pos, bands[index - 1]))
                source = PHOTOS.get(pos, CANDIDATES.get(pos, ""))
                evidence = "航拍可辨" if pos in PHOTOS else "航拍疑似" if pos in CANDIDATES else "游戏推定"
                if pos in DACHUANG:
                    label = "大创路 · " + DACHUANG[pos]
                    source = "武理漫游·鉴湖 17b951b / ridges，投到本地车道，现场待核"
                    evidence = "地图参考"
                else:
                    label = LANDMARKS[pos]
                route["hits"].append([*pos, distance, index, label, source, evidence])
    assert len(routes) == 39 and all(len(pair) == 2 for pair in routes.values())
    ordered = sorted(routes, key=lambda n: ("智慧越卓".index(n[0]), int(n[2:n.index("舍")]), n.endswith("东侧")))
    data = {"roads": roads, "routes": {n: routes[n] for n in ordered}}
    OUT.mkdir(exist_ok=True)
    template = Path(__file__).with_name("commutes.html").read_text(encoding="utf8")
    html = template.replace("/*SURVEY*/null", json.dumps(data, ensure_ascii=False, separators=(",", ":")))
    (OUT / "宿舍通学减速带.html").write_text(html, encoding="utf8")
    with (OUT / "宿舍通学减速带.csv").open("w", encoding="utf-8-sig", newline="") as f:
        writer = csv.writer(f)
        writer.writerow(["宿舍", "目的地", "模型全程米", "模型总条数", "顺序", "距宿舍米", "距上一条米",
                         "模型编号", "中心X", "中心Z", "模型位置", "依据"])
        for dorm in ordered:
            for dest, r in routes[dorm].items():
                prev = 0
                length = r["path"][-1][2]
                for k, (x, z, dist, index, label, source, evidence) in enumerate(r["hits"], 1):
                    assert prev < dist <= length
                    writer.writerow([dorm, dest, round(length), len(r["hits"]), k, round(dist, 1),
                                     round(dist - prev, 1) if k > 1 else "", index, x, z, label,
                                     source or evidence + "，现场待核"])
                    prev = dist


if __name__ == "__main__":
    build(Path(sys.argv[1]))

