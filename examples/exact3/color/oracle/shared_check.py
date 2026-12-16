"""Compile the files a downstream K consumer actually vendors, without Rust."""
from collections import Counter
import json
import os
from pathlib import Path
import subprocess

import identity
import parity
import share

base = Path(os.environ["COLOR_BUILD"]).resolve()/"shared"
laser = os.environ["LASER"]


def client(data):
    # Keep the Rust framing, readers and binary64 comparisons of the full replay.
    source = Path("shared/color_sample_tests.lsrk").read_text()
    replay = Path("oracle/replay.lsrk").read_text()
    source += replay[:replay.index("fn color_match_pixel")]
    source += """fn color_replay(op: u32,s: Slice[u8]) -> bool:
	if op==9 or op==10:
		let w=color_read_w(s:,i: 0)
		if op==9: return color_match_w(s:,i: 0,w: color_new(space: w.space,c: color_components(w),alpha: w.alpha))
		return color_match_t(s:,i: 40,t: color_linear_srgb(w))
	if op==28:
		let index=s.read_u32_le(0)
		let tag=s.read_u32_le(4)
		return color_mix_tag(index)==tag and color_mix_index(tag)==index
	if op!=20: return false
	let how=ColorInterpolation(space: s.read_u32_le(88),hue: s.read_u32_le(92))
	let c=color_mix(a: color_read_w(s:,i: 0),b: color_read_w(s:,i: 40),t: color_read_f(s:,i: 80),how:)
	return f64_to_bits(c.alpha)==s.read_u64_le(120) and color_match_t(s:,i: 96,t: ColorTriple(x: c.x,y: c.y,z: c.z))

"""
    source += replay[replay.index("fn color_rows("):]
    rows = []
    counts = Counter()
    pos = 0
    while pos < len(data):
        end = pos + 4 + int.from_bytes(data[pos:pos+4], "little")
        assert pos+4 < end <= len(data)
        op = data[pos+4]
        if op in (9, 10, 20, 28):
            rows.append(data[pos:end])
            counts[op] += 1
        pos = end
    assert counts == {9: 3, 10: 26, 20: 214, 28: 15}
    for i in range(0, len(rows), 16):
        block = rows[i:i+16]
        raw = "".join(f"\\x{b:02x}" for b in b"".join(block))
        source += f'\npub fn test_samples_{i}() -> bool:\n\treturn color_rows(s: b"{raw}",count: {len(block)})\n'
    return source, counts


def run(profile):
    d = base/profile
    x86 = profile == "x86_64"
    share.vendor(d, x86)
    vectors = Path("oracle/vectors.x86_64.bin" if x86 else "oracle/vectors.bin")
    code, counts = client(vectors.read_bytes())
    entry = d/"client.lsrk"
    entry.write_text(code)
    log = subprocess.run([laser, "test", entry, "--target=native64", "--json"],
                         stdout=subprocess.PIPE, text=True)
    (d/"test.json").write_text(log.stdout)
    if log.returncode:
        print(log.stdout)
        log.check_returncode()
    report = parity.inspect(entry, log.stdout)
    assert report["ok"]
    wasm = d/"client.wasm"
    subprocess.run([laser, "build", entry, "--target=wasm32", "--lean", "--release",
                    "-o", wasm], check=True)
    subprocess.run(["node", "oracle/shared_wasm.js", wasm, d/"test.json"], check=True)
    print(profile, dict(counts), sum(counts.values()), "Rust rows,", report["passed"],
          "tests per arm on native, ASan/UBSan, Pilot and Wasm32", flush=True)


print("Shared color check", identity.tools()["compiler_pin"], flush=True)
share.check()
for profile in ("arm64", "x86_64"):
    run(profile)
