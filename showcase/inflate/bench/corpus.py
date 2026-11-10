#!/usr/bin/env python3
"""Freeze bytes and a source-disjoint split before any timing. No network access."""
import datetime
import gzip
import hashlib
import json
from pathlib import Path
import struct
import subprocess
import sys
import zlib

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
EXT = ROOT.parent / "_src/a0"
EXACT = ROOT.parent / "_src/exact2"
COMMIT = "c789d844475fdefb1223ad495f445928167cf934"
CAN_URL = "https://github.com/c4milo/stdx/releases/download/corpora/cantrbry.tar.gz"
PNG = {
    "parity": ["duo-lab/assets/alpine-water", "messages/assets/tapbacks/heart",
               "color-gallery/assets/srgb-ramp", "color-gallery/assets/p3-16bit-ramp",
               "llp/assets/monitor", "caltrain/assets/caltrain"],
    "heldout": ["duo-lab/assets/ochre-dunes", "messages/assets/tapbacks/laugh",
                "color-gallery/assets/gray-gamma22", "color-gallery/assets/srgb-16bit",
                "llp/assets/sun", "canvas-gallery/assets/tile"],
}
CAN = {
    "parity": ["alice29.txt", "fields.c", "grammar.lsp", "kennedy.xls", "ptt5", "xargs.1"],
    "heldout": ["asyoulik.txt", "cp.html", "lcet10.txt", "plrabn12.txt", "sum"],
}
GZIP = {
    "parity": "game/bench/results/feel-2026-09-18T11-56-12-978Z-exact-120hz-1-attempt1.json.gz",
    "heldout": "game/bench/results/feel-2026-09-18T20-36-09-882Z-three-shipped-1-attempt1.json.gz",
}


def sha(data):
    return hashlib.sha256(data).hexdigest()


def product(path):
    return subprocess.check_output(["git", "-C", str(EXACT), "show", COMMIT + ":" + path])


def png(data):
    assert data[:8] == b"\x89PNG\r\n\x1a\n"
    pos, chunks, header = 8, [], None
    while pos < len(data):
        length = struct.unpack(">I", data[pos:pos + 4])[0]
        kind, body = data[pos + 4:pos + 8], data[pos + 8:pos + 8 + length]
        crc = struct.unpack(">I", data[pos + 8 + length:pos + 12 + length])[0]
        assert zlib.crc32(kind + body) == crc
        if kind == b"IHDR":
            header = dict(zip(["width", "height", "depth", "color", "compression", "filter", "interlace"],
                              struct.unpack(">IIBBBBB", body)))
        if kind == b"IDAT": chunks.append(body)
        pos += length + 12
        if kind == b"IEND": break
    return b"".join(chunks), header


def add(rows, split, family, name, level, framed, raw, origin, metadata):
    assert zlib.decompress(framed) == raw
    assert len(framed) >= 6 and framed[1] & 32 == 0
    stream = zlib.decompressobj(-15)
    assert stream.decompress(framed[2:-4]) + stream.flush() == raw and stream.eof
    stem = f"{split}-{family}-{name}-{level}"
    folder = EXT / "corpus"
    (folder / (stem + ".zlib")).write_bytes(framed)
    (folder / (stem + ".raw")).write_bytes(framed[2:-4])
    (folder / (stem + ".out")).write_bytes(raw)
    rows.append({"id": stem, "split": split, "family": family, "level": level,
                 "origin": origin, "metadata": metadata,
                 "input": "corpus/" + stem + ".zlib", "input_bytes": len(framed), "input_sha256": sha(framed),
                 "raw": "corpus/" + stem + ".raw", "raw_bytes": len(framed) - 6, "raw_sha256": sha(framed[2:-4]),
                 "output": "corpus/" + stem + ".out", "output_bytes": len(raw), "output_sha256": sha(raw)})


def main():
    manifest = HERE / "corpus.jsonl"
    replay = sys.argv[1:] == ["--replay"]
    if manifest.exists() and not replay:
        raise SystemExit("Already frozen; do not silently overwrite the split or bytes.")
    if replay and not manifest.exists(): raise SystemExit("Replay requires the frozen manifest")
    (EXT / "corpus").mkdir(exist_ok=True)
    rows = []
    for split, paths in PNG.items():
        for short in paths:
            path = "apps/" + short + ".png"
            source = product(path)
            framed, header = png(source)
            add(rows, split, "png", short.replace("/", "-"), "original", framed, zlib.decompress(framed),
                {"repo": "exact2", "commit": COMMIT, "path": path, "source_sha256": sha(source)},
                {**header, "source_bytes": len(source), "zlib_flevel": framed[1] >> 6,
                 "encoder_level": "unknown; FLEVEL is only a hint"})
    for split, names in CAN.items():
        for name in names:
            data = (EXT / "canterbury" / name).read_bytes()
            for level in [0, 1, 6, 9]:
                add(rows, split, "canterbury", name, level, zlib.compress(data, level), data,
                    {"url": CAN_URL, "member": name, "source_sha256": sha(data)},
                    {"compressor": "Python zlib " + zlib.ZLIB_RUNTIME_VERSION,
                     "strategy": "Z_DEFAULT_STRATEGY", "window_bits": 15})
    for split, path in GZIP.items():
        source = product(path)
        raw = gzip.decompress(source)
        decoder = zlib.decompressobj(31)
        assert decoder.decompress(source) + decoder.flush() == raw and not decoder.unused_data
        # These exact gzip fixtures have the simple ten-byte header; retain their DEFLATE bytes.
        assert source[:3] == b"\x1f\x8b\x08" and source[3] == 0
        framed = b"\x78\x9c" + source[10:-8] + struct.pack(">I", zlib.adler32(raw))
        add(rows, split, "archived-gzip", "telemetry", "original", framed, raw,
            {"repo": "exact2", "commit": COMMIT, "path": path, "source_sha256": sha(source)},
            {"source_bytes": len(source), "encoder_level": "unknown",
             "transformation": "strip gzip header/CRC/ISIZE; add zlib header and Adler, unchanged DEFLATE"})
    # Different compression levels of the same source stay on the same side.
    hashes = {s: {r["output_sha256"] for r in rows if r["split"] == s} for s in PNG}
    assert not hashes["parity"] & hashes["heldout"], "Source leakage across split"
    encoded = "".join(json.dumps(r, sort_keys=True) + "\n" for r in rows)
    if replay:
        assert encoded == manifest.read_text(), "Regenerated corpus differs from frozen manifest"
        print("Replayed", len(rows), "byte-identical corpus entries; freeze receipt unchanged")
        return
    manifest.write_text(encoded)
    tracked = subprocess.check_output(["git", "-C", str(EXACT), "ls-tree", "-r", "--name-only", COMMIT], text=True).splitlines()
    inventory = []
    for path in tracked:
        if path.endswith(".png") and path.startswith(("apps/", "host/apple/tests/")):
            source = product(path)
            framed, header = png(source)
            decoded = zlib.decompress(framed)
            inventory.append({"path": path, "source_bytes": len(source), "idat_bytes": len(framed),
                              "filtered_bytes": len(decoded), "flevel": framed[1] >> 6, **header})
    (HERE / "recorded/png-inventory.jsonl").write_text("".join(json.dumps(r) + "\n" for r in inventory))
    receipt = {"frozen_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
               "exact2_commit": COMMIT, "manifest_sha256": sha(manifest.read_bytes()), "cases": len(rows),
               "split_policy": "explicit source lists, no decoded SHA shared between splits; frozen before timing",
               "downloads": {p.name: sha(p.read_bytes()) for p in sorted((EXT / "downloads").glob("*.gz"))},
               "scope": "kernel-only inputs; no PNG filtering or gzip framing in timings"}
    (HERE / "recorded/freeze.json").write_text(json.dumps(receipt, indent=2) + "\n")
    print(json.dumps(receipt, indent=2))


if __name__ == "__main__":
    main()
