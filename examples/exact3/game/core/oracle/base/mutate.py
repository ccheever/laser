"""Reject each single edit by a failing test, never a build error."""
import os
from pathlib import Path
import subprocess
import sys

edits = [
    ("width", "raw_bytes<=4294967295", "raw_bytes<4294967295"),
    ("cutoff", "GC_LZ_MIN_BYTES: u32=512", "GC_LZ_MIN_BYTES: u32=513"),
    ("limit", "src.len-(src.len>>3)", "src.len-(src.len>>2)"),
    ("cap", "GC_LZ_MAX_DECODED: u32=268435456", "GC_LZ_MAX_DECODED: u32=268435455"),
    ("last", "let match_limit=size-5", "let match_limit=size-6"),
    ("token", "as_u8((hi<<4)|lo)", "as_u8((hi<<3)|lo)"),
    ("offset", "offset: ip-candidate", "offset: (ip-candidate)+1"),
    ("extended", "as_u8(extra%255)", "as_u8(extra%254)"),
    ("overlap", "let byte=dst[start+j]", "let byte=dst[start]"),
    ("invalid", "status: GC_BLOCK_INVALID, at:", "status: GC_BLOCK_INVALID, at: 0"),
    ("decode", "let bytes=run.bytes+4", "let bytes=run.bytes+3"),
    ("prefix", "result.length=used", "result.length=0"),
    ("publish", "result.length+=used", "result.length+=0"),
    ("refusal", "if not fits: return gc_lz_full()", "if not fits: return gc_lz_raw()"),
    ("fault", "if fault: tick.value=now", "if fault: tick.value=at"),
    ("mix", "x>>30", "x>>29"),
    ("index", "word: as_u64(index)", "word: 0"),
    ("fnv", "0x100000001b3", "0x100000001b5"),
    ("entity", "as_u64(entity.generation)<<32", "as_u64(entity.generation)<<31"),
    ("numeric", "GcRollKey(kind: 2,", "GcRollKey(kind: 1,"),
    ("text", "GcRollKey(kind: 3,", "GcRollKey(kind: 2,"),
    ("custom", "GcRollKey(kind:, value:)", "GcRollKey(kind: 3, value:)"),
    ("id", "0x14819e0325ef024d", "0x14819e0325ef024e"),
    ("utf8", "hi=159", "hi=160"),
    ("selector", "selector!=0", "selector==0"),
    ("span", "span.count<=limit-first", "span.count<limit-first"),
    ("phase", "bits>65535", "bits>65536"),
    ("late", "tick: at.value", "tick: clock.tick"),
    ("clock", "tick: clock.tick", "tick: 0"),
]
source = Path("tests.lsrk").read_text()
failed = []
for name, original, changed in edits:
    assert source.count(original) == 1, original
    path = Path(name + ".lsrk")
    path.write_text(source.replace(original, changed))
    trial = subprocess.run([os.environ["LASER"], "test", str(path), "--target=native64"],
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    Path(name + ".log").write_text(trial.stdout)
    if trial.returncode == 0 or "FAIL test_gc_" not in trial.stdout:
        print(name, trial.stdout)
        failed.append(name)
if failed:
    sys.exit(f"surviving or invalid mutations: {failed}")
print(f"rejected {len(edits)} mutations")
