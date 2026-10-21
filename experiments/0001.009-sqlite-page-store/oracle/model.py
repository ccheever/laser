"""Independent byte decoder and finite storage model; no native code is imported."""

import hashlib
import struct


PAGE = 512
FILES = ("db", "journal")


class FormatError(ValueError):
    pass


def require(condition, message):
    if not condition:
        raise FormatError(message)


def fnv(data):
    value = 14695981039346656037
    for byte in data:
        value = ((value ^ byte) * 1099511628211) & ((1 << 64) - 1)
    return value


def u16(data, offset):
    return struct.unpack_from("<H", data, offset)[0]


def u32(data, offset):
    return struct.unpack_from("<I", data, offset)[0]


def u64(data, offset):
    return struct.unpack_from("<Q", data, offset)[0]


def decode(data):
    """Validate the complete two-level tree, not just reachable row payloads."""
    require(3 * PAGE <= len(data) <= 32 * PAGE, "database length bound")
    require(len(data) % PAGE == 0, "partial database page")
    pages = [data[n:n + PAGE] for n in range(0, len(data), PAGE)]
    for number, page in enumerate(pages):
        require(u64(page, 504) == fnv(page[:504]), f"page {number} checksum")
    meta, root = pages[:2]
    require(meta[:8] == b"FPGSTORE", "database magic")
    require(u32(meta, 8) == 1, "database version")
    require(u32(meta, 12) == len(pages), "page count")
    require(not any(meta[20:24] + meta[32:504]), "metadata reserved bytes")
    require(u16(root, 0) == 2, "root type")
    count = u16(root, 2)
    require(1 <= count <= 30, "root capacity")
    require(count == len(pages) - 2, "unreferenced or missing leaf")
    require(not any(root[4:16] + root[16 + count * 16:504]), "root reserved bytes")
    rows, children, maxima, nexts = [], [], [], []
    for index in range(count):
        offset = 16 + 16 * index
        maximum, child, reserved = struct.unpack_from("<QII", root, offset)
        require(reserved == 0, "root entry reserved bytes")
        require(2 <= child < len(pages) and child not in children, "child reference")
        leaf = pages[child]
        require(u16(leaf, 0) == 1, "leaf type")
        size = u16(leaf, 2)
        require(size <= 30, "leaf capacity")
        require(not any(leaf[8:16] + leaf[16 + 16 * size:504]), "leaf reserved bytes")
        local = [struct.unpack_from("<QQ", leaf, 16 + 16 * n) for n in range(size)]
        require(all(a[0] < b[0] for a, b in zip(local, local[1:])), "leaf key order")
        require(maximum == (local[-1][0] if local else 0), "separator maximum")
        require(size > 0 or count == 1, "empty noninitial leaf")
        children.append(child)
        maxima.append(maximum)
        nexts.append(u32(leaf, 4))
        rows.extend(local)
    require(nexts == children[1:] + [0], "leaf chain")
    require(all(a < b for a, b in zip(maxima, maxima[1:])), "root separator order")
    require(all(a[0] < b[0] for a, b in zip(rows, rows[1:])), "global key order")
    require(len(rows) == u32(meta, 16), "record count")
    return rows


def decode_journal(data):
    require(len(data) >= 64, "short journal header")
    require(data[:8] == b"FJNL0001", "journal magic")
    require(not any(data[24:56]), "journal reserved bytes")
    require(u64(data, 56) == fnv(data[:56]), "journal header checksum")
    length = u64(data, 8)
    require(len(data) == 64 + length, "journal length")
    require(u64(data, 16) == fnv(data[64:]), "journal body checksum")
    return decode(data[64:])


def write_bytes(original, offset, payload):
    require(0 <= offset <= 65536 and offset + len(payload) <= 65536, "model write bound")
    if not payload:
        return original
    value = bytearray(original)
    if len(value) < offset + len(payload):
        value.extend(b"\0" * (offset + len(payload) - len(value)))
    value[offset:offset + len(payload)] = payload
    return bytes(value)


def mutate(images, event, payload=None, offset=None):
    result = dict(images)
    file = event["file"]
    if event["op"] == "write":
        data = bytes.fromhex(event.get("data", "")) if payload is None else payload
        result[file] = write_bytes(result[file], event.get("offset", 0) if offset is None else offset, data)
    elif event["op"] == "truncate":
        size = int(event.get("effect", event.get("length", 0)))
        require(0 <= size <= 65536, "model truncate bound")
        result[file] = result[file][:size].ljust(size, b"\0")
    return result


def effect_happened(event):
    if event["op"] == "write":
        return bool(event.get("data"))
    return bool(event.get("applied", event.get("ok", False)))


def image_key(images):
    return hashlib.sha256(b"".join(len(images[f]).to_bytes(8, "little") + images[f] for f in FILES)).hexdigest()


def crash_images(initial, trace, only_final=False):
    """Every event prefix, with declared finite loss/reorder/tear schedules.

    A successful per-file fsync commits that file's complete volatile image.
    Unsynced mutations may persist independently. We test all/lost, reverse
    ordering, each mutation alone, each 512-byte sector alone, sector boundary
    prefixes/suffixes, and the listed byte boundaries. This is deliberately
    not exhaustive arbitrary combinations of torn bytes or filesystem behavior.
    """
    durable, volatile, pending, acknowledged = dict(initial), dict(initial), [], False
    for prefix in range(len(trace) + 1):
        selected = not only_final or prefix == len(trace)
        candidates = [("lost", durable), ("all", volatile)] if selected else []
        reversed_image = dict(durable)
        for event in (reversed(pending) if selected else []):
            reversed_image = mutate(reversed_image, event)
        if selected:
            candidates.append(("reverse", reversed_image))
        for number, event in enumerate(pending if selected else []):
            candidates.append((f"only-{number}", mutate(durable, event)))
            if event["op"] != "write":
                continue
            data = bytes.fromhex(event["data"])
            length = len(data)
            cuts = {0, 1, 7, 8, 15, 16, 31, 32, 55, 56, 63, 64, length // 2, length - 1, length}
            cuts.update(range(0, length + 1, 512))
            for cut in sorted(n for n in cuts if 0 <= n <= length):
                candidates.append((f"only-{number}-prefix-{cut}", mutate(durable, event, data[:cut])))
                candidates.append((f"only-{number}-suffix-{cut}", mutate(durable, event, data[cut:], event.get("offset", 0) + cut)))
            for sector in range(0, length, 512):
                candidates.append((f"only-{number}-sector-{sector}", mutate(durable, event, data[sector:sector + 512], event.get("offset", 0) + sector)))
        for schedule, images in candidates:
            yield {"prefix": prefix, "schedule": schedule, "ack": acknowledged}, dict(images)
        if prefix == len(trace):
            break
        event = trace[prefix]
        operation, file = event["op"], event.get("file")
        if operation in ("write", "truncate") and file in FILES and effect_happened(event):
            volatile = mutate(volatile, event)
            pending.append(event)
        elif operation == "sync" and file in FILES and effect_happened(event):
            durable[file] = volatile[file]
            pending = [value for value in pending if value["file"] != file]
        elif operation == "ack" and event.get("ok", True):
            acknowledged = True
