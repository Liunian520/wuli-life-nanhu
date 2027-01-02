"""Bake the supplied Blender 4.5 sculpture for the Invasion renderer.

Run with Python + numpy, Pillow and zstandard (built-in zstd on 3.14).
Only the known source is supported. Never load or run embedded scripts.
Usage: python tools/import_naiwa.py path/to/frog.blend
"""
import hashlib
import io
from pathlib import Path
import struct
import sys

from pack_mesh import pack
from pack_atlas import rgba_webp

import numpy as np
from PIL import Image

ASSETS = Path(__file__).resolve().parents[1] / "assets"


def read_blend(path):
    data = Path(path).read_bytes()
    if hashlib.sha256(data).hexdigest() != "97a342f233378a0b728ecd81e2bc15d39309d83b681adb49ddc415b4581f469b":
        raise ValueError("Expected the supplied frog.blend (Naiwa Hub dot-naiwa-0243)")
    try:
        from compression import zstd
        data = zstd.decompress(data)
    except ImportError:
        import zstandard
        with zstandard.ZstdDecompressor().stream_reader(io.BytesIO(data)) as stream:
            data = stream.read()
    # Block order is pinned by the source hash. Read only mesh layers and packed albedo.
    assert data.startswith(b"BLENDER-v405")
    blocks = []
    pos = 12
    while pos < len(data):
        size = struct.unpack_from("<I", data, pos + 4)[0]
        blocks.append(data[pos + 24:pos + 24 + size])
        pos += size + 24
    xyz = np.frombuffer(blocks[951], "<f4").reshape(-1, 3)
    points = xyz[:, [0, 2, 1]] * [26, 26, -26]
    corners = np.frombuffer(blocks[957], "<i4")
    uv = np.frombuffer(blocks[959], "<f4").reshape(-1, 2).copy()
    uv[:, 1] = 1 - uv[:, 1]
    offsets = np.frombuffer(blocks[962], "<i4")
    assert set(np.diff(offsets)) == {3, 4}
    triangles = np.concatenate([offsets[:-1, None] + [0, 1, 2],
                                offsets[:-1][np.diff(offsets) == 4, None] + [0, 2, 3]])
    # Keep every decoded channel, including RGB under transparent pixels.
    with Image.open(io.BytesIO(blocks[1068])) as texture:
        (ASSETS / "naiwa.webp").write_bytes(rgba_webp(texture.convert("RGBA")))
    return points, corners[triangles], uv[triangles]


def close_cut(points, faces, uv, arm):
    """Close both sides of the fused armpit. Duplicate the seam for independent motion."""
    edges = np.concatenate([faces[:, [i, (i + 1) % 3]] for i in range(3)])
    _, idx, counts = np.unique(np.sort(edges, axis=1), axis=0, return_index=True, return_counts=True)
    boundary = edges[idx[counts == 1]]
    # Roll the exposed side into a rounded strip. Keep both ends of the cut closed.
    extra, caps = [], []
    for side in [-1, 1]:
        ring = boundary[points[boundary[:, 0], 0] * side > 0]
        keys, path = np.unique(ring, return_inverse=True)
        path = path.reshape(-1, 2)
        base = points[keys]
        prev = ring
        center = np.array([side * (5.35 if arm else 5.97), 14., .32])
        for t in [.22, .48, .75]:
            layer = (1 - t) * base + t * center
            layer[:, 1] = base[:, 1] * (1 - t * .38) + 14 * t * .38
            layer[:, 0] += side * ((-.28 if arm else .15) * np.sin(np.pi*t)
                                  - .12 * np.maximum(layer[:, 1] - 15, 0))
            nxt = path + len(points) + len(extra)
            extra.extend(layer)
            caps.extend(np.column_stack([prev[:, 1], prev[:, 0], nxt[:, 0]]))
            caps.extend(np.column_stack([prev[:, 1], nxt[:, 0], nxt[:, 1]]))
            prev = nxt
        caps.extend(np.column_stack([prev[:, 1], prev[:, 0], np.full(len(prev), len(points)+len(extra))]))
        extra.append(center)
    points = np.vstack([points, extra])
    triangles = np.vstack([faces, caps])
    uv = np.concatenate([uv, np.zeros((len(caps), 3, 2))])
    # Relax the saw-toothed edge left by cutting through a triangle strip.
    # Only move the cut and its new interior, never the painted silhouette.
    border = np.unique(np.asarray(caps))
    active = border
    blend = np.zeros(len(points))
    blend[border] = 1
    # Fade the new skin into the painted texels over three rings.
    for strength in [.83, .48, .15]:
        neighbours = triangles[np.isin(triangles, active).any(axis=1)]
        active = np.unique(neighbours)
        blend[active] = np.maximum(blend[active], strength)
    src = triangles.ravel()
    dst = triangles[:, [1, 2, 0]].ravel()
    mask = np.isin(src, active)
    src, dst = src[mask], dst[mask]
    degree = np.bincount(src, minlength=len(points))[active, None]
    def smooth(field, steps):
        buf = np.zeros_like(field)
        for _ in range(steps):
            buf.fill(0)
            np.add.at(buf, src, field[dst])
            field[active] = .5 * field[active] + .5 * buf[active] / degree
    smooth(points, 7)
    tri = points[triangles]
    normals = np.zeros_like(points)
    cross = np.cross(tri[:, 1]-tri[:, 0], tri[:, 2]-tri[:, 0])
    for corner in triangles.T:
        np.add.at(normals, corner, cross)
    smooth(normals, 5)
    normals /= np.maximum(np.linalg.norm(normals, axis=1, keepdims=True), 1e-10)
    flags = np.rint(blend*127).astype(int)*2 + int(arm)
    return points, triangles, uv, normals, flags


def bake(path):
    points, faces, uv = read_blend(path)
    x, y, z = points[faces].mean(axis=1).T
    cut = np.interp(y, [7.75, 8, 10.2, 11.5, 13.6, 15, 17, 18, 19.5],
                    [10, 4.98, 5.56, 5.68, 5.76, 5.52, 5.02, 4.85, 5.22])
    hands = (abs(x) > cut - .09 * z) & (y < 19.5)
    with io.BytesIO() as out:
        out.write(b"NHF1")
        for arm in (False, True):
            m = hands == arm
            p, f, tex, norm, flags = close_cut(points, faces[m], uv[m], arm)
            # Sort by height to minimize duplicate vertices between WebGL 1 batches.
            order = np.argsort(p[f, 1].mean(axis=1), kind="stable")
            for ids in np.array_split(order, (len(f)+3899)//3900):
                lookup = {}
                indices = []
                for i in ids:
                    for j, (u, v) in zip(f[i], tex[i]):
                        key = (j, round(float(u)*65535), round(float(v)*65535), flags[j])
                        indices.append(lookup.setdefault(key, len(lookup)))
                assert len(lookup) < 6000
                out.write(struct.pack("<HH", len(lookup), len(indices)))
                pos = np.rint(p * 1000).astype(int)
                ns = np.rint(norm * 127).astype(int)
                for j, u, v, flag in lookup:
                    out.write(struct.pack("<3h2H3bB", *pos[j], u, v, *ns[j], flag))
                out.write(np.array(indices, dtype="<u2").tobytes())
        (ASSETS / "naiwa.mesh").write_bytes(pack(out.getvalue()))


if __name__ == "__main__":
    bake(sys.argv[1])
