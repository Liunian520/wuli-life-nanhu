"""Bake the supplied Little Naiwa GLB, including its vertex pigment and four LODs.

Usage: python tools/import_little.py path/to/little-asset-pack.zip
Requires NumPy only. The fixed source hash pins the node layout and accessor formats.
"""
import hashlib
import io
import json
from pathlib import Path
import struct
import sys
import zipfile

from pack_mesh import pack

import numpy as np

HASH = "df32646042342bf50e1e9f851acb813a35f9ce709ef014425b80214cc2d39a38"
OUTPUT = Path(__file__).resolve().parents[1] / "assets" / "little.mesh"


def primitives(path):
    with zipfile.ZipFile(path) as archive:
        name = "little/little.glb"
        if archive.getinfo(name).file_size != 3250804:
            raise ValueError("Unexpected little.glb size")
        data = archive.read(name)
    if hashlib.sha256(data).hexdigest() != HASH:
        raise ValueError("Expected Little Naiwa dot-naiwa-1164")
    size = struct.unpack_from("<I", data, 12)[0]
    doc = json.loads(data[20:20 + size])
    buf = data[28 + size:]

    def array(i):
        acc = doc["accessors"][i]
        view = doc["bufferViews"][acc["bufferView"]]
        dtype = {5126: "<f4", 5123: "<u2"}[acc["componentType"]]
        count = acc["count"] * (3 if acc["type"] == "VEC3" else 1)
        return np.frombuffer(buf, dtype, count, view["byteOffset"]).reshape(-1, 3)

    root = doc["nodes"][doc["scenes"][0]["nodes"][0]]
    for mesh in doc["meshes"]:
        primitive = mesh["primitives"][0]
        attrs = primitive["attributes"]
        pos = array(attrs["POSITION"]) + root["translation"]
        normal = array(attrs["NORMAL"])
        material = primitive["material"]
        if "COLOR_0" in attrs:
            rgb = array(attrs["COLOR_0"])
        else:
            factors = doc["materials"][material]["pbrMetallicRoughness"]["baseColorFactor"]
            rgb = np.broadcast_to(factors[:3], pos.shape)
        yield material, pos, normal, rgb, array(primitive["indices"])


def simplify(p, n, rgb, faces, spacing):
    # Average only within one primitive. The smile, corneas and body never weld.
    cells = np.rint(p / spacing).astype(int)
    _, group = np.unique(cells, axis=0, return_inverse=True)
    group = group.ravel()
    count = np.bincount(group)[:, None]

    def mean(a):
        return np.stack([np.bincount(group, weights=v) for v in a.T], axis=1) / count

    xyz = mean(p)
    for axis in range(3):
        xyz[group[p[:, axis].argmin()], axis] = p[:, axis].min()
        xyz[group[p[:, axis].argmax()], axis] = p[:, axis].max()
    normal = mean(n)
    normal /= np.maximum(np.linalg.norm(normal, axis=1, keepdims=True), 1e-8)
    triangles = group[faces]
    triangles = triangles[np.all(triangles != np.roll(triangles, 1, axis=1), axis=1)]
    _, keep = np.unique(np.sort(triangles, axis=1), axis=0, return_index=True)
    return xyz, normal, mean(rgb), triangles[keep]


def batches(material, p, n, rgb, faces, spacing):
    if material == 1:
        spacing *= 0.32
    elif material == 0:
        spacing = 0
    if spacing:
        p, n, rgb, faces = simplify(p, n, rgb, faces, spacing)
    srgb = np.where(rgb <= 0.0031308, 12.92 * rgb, 1.055 * rgb ** (1 / 2.4) - 0.055)
    vertices = np.empty(len(p), dtype=[("xyz", "<i2", 3), ("normal", "i1", 3), ("color", "u1", 3)])
    vertices["xyz"] = np.rint(p * 15000)
    vertices["normal"] = np.rint(n * 127)
    vertices["color"] = np.rint(np.clip(srgb, 0, 1) * 255)
    # Spatial sorting reduces duplicated vertices along the WebGL batch boundaries.
    faces = faces[np.argsort(p[faces, 1].mean(axis=1), kind="stable")]
    for part in np.array_split(faces, (len(faces) + 3899) // 3900):
        used, indices = np.unique(part.ravel(), return_inverse=True)
        assert len(used) < 6000
        block = struct.pack("<BHH", material, len(used), len(indices))
        yield block + vertices[used].tobytes() + indices.astype("<u2").tobytes(), len(part)


def bake(path):
    model = list(primitives(path))
    out = io.BytesIO()
    out.write(b"NLF1")
    for spacing in (0, .045, .092, .18):
        level = [batch for mesh in model for batch in batches(*mesh, spacing)]
        print("spacing", spacing, "triangles", sum(count for _, count in level))
        out.write(struct.pack("<H", len(level)))
        for block, _ in level:
            out.write(block)
    OUTPUT.write_bytes(pack(out.getvalue()))


if __name__ == "__main__":
    bake(sys.argv[1])
