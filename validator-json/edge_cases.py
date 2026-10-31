#!/usr/bin/env python3
"""[inferred] Directed profile edges, independent of the parser implementations."""
import json
from pathlib import Path


def cases():
    for byte in range(32):
        yield "raw-control", b'"' + bytes([byte]) + b'"', False
    escapes = b'"\\/bfnrt'
    for byte in range(256):
        yield "escape-byte", b'"\\' + bytes([byte]) + b'"', byte in escapes
    for scalar in [0, 31, 32, 127, 128, 2047, 2048, 0xd7ff, 0xe000,
                   0xffff, 0x10000, 0x10ffff]:
        raw = chr(scalar).encode("utf-8")
        if scalar >= 32:
            yield "raw-scalar-boundary", b'"' + raw + b'"', True
        if scalar <= 0xffff:
            escaped = f'"\\u{scalar:04x}"'
        else:
            n = scalar - 0x10000
            escaped = f'"\\u{0xd800 + n // 1024:04x}\\u{0xdc00 + n % 1024:04x}"'
        yield "escaped-scalar-boundary", escaped.encode(), True
    for hi in [0xd800, 0xdbff]:
        for lo in [0xdc00, 0xdfff]:
            yield "surrogate-pair-boundary", f'"\\u{hi:04x}\\u{lo:04x}"'.encode(), True
    for text in ['"\\ud800x"', '"\\ud800\\ud800"', '"\\udc00\\ud800"',
                 '"\\udbff\\u0000"', '"\\ud800\\n"']:
        yield "surrogate-refusal", text.encode(), False
    for invalid in [b'\xc0\xaf', b'\xc1\xbf', b'\xc2', b'\xe0\x80\x80',
                    b'\xed\xa0\x80', b'\xed\xbf\xbf', b'\xf0\x80\x80\x80',
                    b'\xf4\x90\x80\x80', b'\xf5\x80\x80\x80', b'\xff']:
        yield "invalid-raw-utf8", b'"' + invalid + b'"', False
    yield "duplicate-equivalent-keys", b'{"x":0,"\\u0078":1,"x":2}', True
    yield "no-unicode-normalization", ' ["e\u0301", "\u00e9"] '.encode(), True
    for n in [-(1 << 63)-1, -(1 << 63), -(1 << 63)+1, (1 << 63)-1,
              1 << 63, (1 << 64)-1, 1 << 64]:
        yield "integer-boundary", str(n).encode(), -(1 << 63) <= n < (1 << 64)
    midpoint = (1 << 1024) - (1 << 970)
    for sign in ["", "-"]:
        for n in [midpoint-1, midpoint, midpoint+1]:
            for suffix in [".0", "e0"]:
                yield "exact-decimal-boundary", (sign + str(n) + suffix).encode(), n < midpoint
        yield "fraction-below-midpoint", (sign + str(midpoint-1) + ".999999").encode(), True
        yield "fraction-at-midpoint", (sign + str(midpoint) + ".000000").encode(), False
        yield "exponent-scale-at-midpoint", (sign + str(midpoint) + "0e-1").encode(), False
    for n in [100, 10000]:
        yield "long-coefficient-cancellation", ("0." + "0"*n + "1e" + str(n+1)).encode(), True
    for number, valid in [("-0", True), ("-0.0", True), ("-0e0", True),
                          ("1e" + "9"*1000, False), ("1e-" + "9"*1000, True),
                          ("0e" + "9"*1000, True), ("01.0", False),
                          ("0x1", False), ("1.e0", False), ("1e+", False)]:
        yield "number-grammar-and-exponent", number.encode(), valid
    for whitespace in [b' ', b'\t', b'\r', b'\n', b' \t\r\n']:
        yield "json-whitespace", whitespace + b'{"a": [0, true, null]}' + whitespace, True
    for whitespace in [b'\x0b', b'\x0c', b'\x85', '\u00a0'.encode(), '\ufeff'.encode()]:
        yield "non-json-whitespace", whitespace + b'0', False
    for depth in [1023, 1024, 1025]:
        valid = depth <= 1024
        yield "empty-array-depth", b'['*depth + b']'*depth, valid
        yield "object-depth", b'{"a":'*depth + b'0' + b'}'*depth, valid
        yield "empty-object-depth", b'{"a":'*(depth-1) + b'{}' + b'}'*(depth-1), valid
        yield "array-with-empty-object-depth", b'['*(depth-1) + b'{}' + b']'*(depth-1), valid
        yield "alternating-depth", b'[{"a":'*(depth//2) + (b'[' if depth % 2 else b'') + b'0' + \
            (b']' if depth % 2 else b'') + b'}]'*(depth//2), valid
    size = 64 * 1024 * 1024
    yield "size-limit-inclusive", b'0' + b' '*(size-1), True
    yield "size-limit-exceeded", b'0' + b' '*size, False


def append(directory):
    """[inferred] Extend the existing exported harness suite without changing it."""
    directory = Path(directory)
    paths = (directory / "all.txt").read_text().splitlines()
    metadata = (directory / "cases.jsonl").read_text()
    additions = []
    for label, data, expected in cases():
        index = len(paths)
        path = directory / f"edge-{index:05}.json"
        path.write_bytes(data)
        paths.append(str(path))
        additions.append(json.dumps({"index": index, "label": label, "expected": expected}))
    (directory / "all.txt").write_text("\n".join(paths) + "\n")
    (directory / "cases.jsonl").write_text(metadata + "\n".join(additions) + "\n")
    return len(additions)
