"""Replay the independent audit's UCD input shapes against the pinned Rust test and K."""
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

work = Path(os.environ["TMPDIR"])
here = Path(__file__).resolve().parent
base = work / "reconstructed"


def cases():
    def amended(file, text):
        return {file: (base / (file + ".txt")).read_bytes() + text}

    width = (base / "EastAsianWidth.txt").read_bytes()
    line_break = (base / "LineBreak.txt").read_bytes()
    header, body = line_break.split(b"\n", 1)
    yield "overwritten", amended("LineBreak", b"0041 ; Bogus\n0041 ; AL\n"), 0
    yield "overwritten-default", {"LineBreak": header + b"\n# @missing: 0041; Bogus\n" + body}, 0
    yield "unknown-default", {"LineBreak": line_break.replace(
        b"0000..0008 ; CM # range", b"# @missing: 0000..0008; Bogus")}, 0x110004
    yield "straddling", amended("LineBreak", b"D7FF..D800 ; XX\n"), 0
    yield "straddling-bad", amended("LineBreak", b"D7FF..D800 ; Bogus\n"), 0x110005
    yield "surrogate-pict", amended("emoji-data", b"D800..DFFF ; Extended_Pictographic\n"), 0
    yield "surrogate-mirror", amended("BidiMirroring", b"D800 ; 0041\n"), 0
    yield "descending", amended("EastAsianWidth", b"0042..0040 ; Na\n"), 0x110005
    yield "empty-unknown", amended("EastAsianWidth", b"0042..0041 ; Bogus\n"), 0
    yield "restored", amended("ScriptExtensions", b"30FC ;\n30FC ; Hiragana Katakana\n"), 0
    yield "unused-script", amended("Scripts", b"D800..DFFF ; Bogus\n"), 0
    yield "empty-extensions", amended("ScriptExtensions", b"0041 ; # no names\n"), 0
    yield "surrogate-no-alias", amended("LineBreak", b"D800..DFFF ; SG # surrogates\n"), 0
    yield "empty-inclusive", amended("EastAsianWidth", b"0042..0041 ; Na # range\n"), 0
    yield "control", {}, 0
    wide = b"3250..A48C ; W # range"
    assert wide in width
    yield "narrow-width", {"EastAsianWidth": width.replace(
        wide, b"3250..33FF ; W\n# @missing: 3400..4DBF; W\n4DC0..A48C ; W")}, 0
    yield "alternate-alias", {"EastAsianWidth": width.replace(
        wide, b"# @missing: 3250..A48C; altW")}, 0
    yield "format", {"EastAsianWidth": width.replace(
        wide, "3250..a48c;W # 界\n".encode()).rstrip().replace(b"\n", b"\r\n")}, 0
    yield "version-12", {"EastAsianWidth": b"\n" * 11 + width}, 0
    yield "version-13", {"EastAsianWidth": b"\n" * 12 + width}, 0x110002
    yield "outside", amended("EastAsianWidth", b"110000 ; Na\n"), 0x110005
    yield "surrogate-alias", {**amended("LineBreak", b"D800..DFFF ; SG\n"),
                              **amended("PropertyValueAliases", b"lb ; SG ; Surrogate\n")}, 0
    yield "mirror-range", amended("BidiMirroring", b"0041..0042 ; 0043\n"), 0x110005
    yield "bad-kind", amended("BidiBrackets", b"0041 ; 0042 ; x\n"), 0x110005
    yield "bad-utf8", amended("LineBreak", b"#\xff\n"), 0x110008
    yield "empty-file", {"LineBreak": b""}, 0x110002
    yield "bad-default", amended("EastAsianWidth", b"# @missing: 110000; W\n"), 0x110004
    yield "extra-extension", amended("ScriptExtensions", b"0041 ; Latin Latin\n"), 0x41
    yield "short-extension", amended("ScriptExtensions", b"30FC ; Hiragana\n"), 0x30fc
    yield "unknown-extension", amended("ScriptExtensions", b"0041 ; xyz\n"), 0x41
    yield "padded-InCB", amended("DerivedCoreProperties",
                                 b"# @missing: 0000..10FFFF  ; InCB ; None\n"), 0


def check(cmd, env, log):
    run = subprocess.run(cmd, cwd=work, env=env, text=True,
                         stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    log.write_text(run.stdout)
    return run.returncode, run.stdout


failures = []
for name, edits, status in cases():
    with tempfile.TemporaryDirectory(dir=work) as directory:
        shutil.copytree(base, directory, dirs_exist_ok=True)
        for file, content in edits.items():
            (Path(directory) / (file + ".txt")).write_bytes(content)
        env = dict(os.environ, EXACT_UCD_DIR=directory)
        rust = ["cargo", "test", "--manifest-path", "reference/Cargo.toml", "--offline",
                "--locked", "--release", "-p", "exact-text-tables", "--test", "ucd_roundtrip",
                "unicode_full", "--", "--ignored"]
        rc, output = check(rust, env, work / f"{name}.rust.log")
        ok = (rc == 0 and "1 passed" in output) if not status else (
            rc == 101 and "unicode_full_table_roundtrip ... FAILED" in output)
        if not ok:
            failures.append((name, "Rust", output[-400:]))
        for arm, cmd in [("native", ["./read-ucd"]), ("wasm", ["node", here / "ucd.mjs"])]:
            rc, output = check(cmd, env, work / f"{name}.{arm}.log")
            ok = (rc == 0 and "matched 13 properties" in output) if not status else (
                rc != 0 and f"returned {status:#x}" in output)
            if not ok:
                failures.append((name, arm, output[-400:]))
        print("UCD variant", name, "expected", hex(status), flush=True)
for failure in failures:
    print(failure)
assert not failures
print("All UCD variants agreed")
