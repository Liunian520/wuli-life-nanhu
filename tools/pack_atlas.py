"""Repack an authorized field atlas without resizing or changing any RGBA bytes."""
import argparse
import io
from pathlib import Path
import struct

from PIL import Image


def rgba_webp(image, method=4, quality=85):
    output = io.BytesIO()
    image.save(output, "WEBP", lossless=True, exact=True, method=method, quality=quality)
    data = bytearray(output.getvalue())
    if data[12:16] != b"VP8L" or data[20] != 0x2f:
        raise ValueError("Expected a simple lossless WebP stream")
    # VP8L alpha_is_used is a hint. Preserve the RGBA plane even for opaque
    # strips, avoiding an extra RGBA -> RGB -> RGBA conversion at runtime.
    data[24] |= 0x10
    decoded = Image.open(io.BytesIO(data)).convert("RGBA")
    if decoded.tobytes() != image.convert("RGBA").tobytes():
        raise ValueError("Lossless round trip failed")
    return data


def pack(image):
    if image.size not in ((1536, 3072), (2048, 2048)):
        raise ValueError("Unexpected field atlas dimensions")
    result = bytearray(struct.pack("<4sHH", b"NW01", *image.size))
    for y in range(0, image.height, 512):
        strip = image.crop((0, y, image.width, y + 512))
        data = rgba_webp(strip, method=5, quality=95)
        result.extend(struct.pack("<I", len(data)))
        result.extend(data)
    return bytes(result)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("destination", type=Path)
    args = parser.parse_args()
    if args.destination.suffix != ".atlas":
        parser.error("Use an .atlas destination")
    with Image.open(args.source) as original:
        packed = pack(original)
    with args.destination.open("xb") as file:
        file.write(packed)
