"""Lossless packing of the existing exported character batches (standard library only)."""
import struct
import zlib


def _lanes(data, width):
    # Neighboring vertices have similar high bytes. Keep the order and precision.
    for i in range(width):
        lane = data[i::width]
        delta = bytes((x - y) & 255 for x, y in zip(lane, b'\0' + lane))
        best = min((lane, delta), key=lambda v: len(zlib.compress(v, 5)))
        yield best, best != lane


def pack(data):
    """One bounded stream per batch. Little frog LODs stay independently readable."""
    tag = data[:4]
    vertex, face = {b'NLF1': (12, 2), b'NHF1': (14, 2), b'MJG2': (12, 9), b'MJR1': (12, 9)}[tag]
    little = tag == b'NLF1'
    result = bytearray(b'NMZ1' + tag)
    ptr = 4
    for _ in range(4 if little else 1):
        if little:
            count, = struct.unpack_from('<H', data, ptr)
            result.extend(data[ptr:ptr+2])
            ptr += 2
        else:
            count = None
        while (ptr < len(data) if count is None else count > 0):
            if little:
                result.append(data[ptr])
                ptr += 1
                count -= 1
            nv, nf = struct.unpack_from('<HH', data, ptr)
            ptr += 4
            lanes = []
            for n, width in ((nv, vertex), (nf, face)):
                end = ptr + n * width
                if not n or end > len(data):
                    raise ValueError("Truncated or empty mesh batch")
                lanes.extend(_lanes(data[ptr:end], width))
                ptr = end
            flags = sum(int(delta) << i for i, (_, delta) in enumerate(lanes))
            raw = b''.join(part for part, _ in lanes)
            if len(raw) > 512 * 1024:
                raise ValueError("Split the mesh at a batch boundary")
            packed = zlib.compress(raw, 9)
            result.extend(struct.pack('<HHII', nv, nf, flags, len(packed)))
            result.extend(packed)
    if ptr != len(data):
        raise ValueError("Unexpected trailing bytes")
    return bytes(result)
