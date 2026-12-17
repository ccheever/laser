"""@ref LLP 0049.008#observation — one guard change at a time on Darwin Arm64."""
from collections import Counter
import json
import os
import re
from pathlib import Path
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
LASER = Path(os.environ["LASER"]).resolve()


def programs():
    head = (HERE.parent/"carry.lsrk").read_text().split("@export_abi")[0] + "\n"
    part = (HERE/"part.inc").read_text()
    yield "original", head + part, 25
    caller = part.replace("or mid>n: return 0",
                          "or mid>n or uses.len!=n or incoming.len!=n or after.len!=n or state.len<4: return 0")
    yield "caller", head + caller, 21
    helper = caller.replace("  var p=state[0]",
                            "  if high>defs.len or uses.len<high or incoming.len<high or after.len<high"
                            " or state.len<4 or (high&3)!=0 or (low&3)!=0 or low>high: return 0\n  var p=state[0]")
    yield "helper", head + helper, 1
    bits = helper.replace("invariant i<=high", "invariant i<=high and (i&3)==0")
    yield "bits", head + bits, 1
    yield "public", head + bits.replace("fn part(", "pub fn part("), 1
    yield "linear", head + helper.replace("while i>low:", "while i>=4 and i>low:"), 0


# Pinned offsets in the Rust-linked Darwin trial. A compiler or linker
# layout change requires fresh inspection before comparing results.
SITES = {
    "original": [("split_scan", 0x124), ("part", 0x110)],
    "caller": [("split_scan", 0xa4), ("split_scan", 0x14c)],
    "linear": [("split_scan", 0x80), ("split_scan", 0x10c)],
}
SITES.update(dict.fromkeys(("helper", "bits", "public"),
                           [("split_scan", 0x80), ("split_scan", 0x108)]))


def inspect(exe, name, words):
    listing = subprocess.check_output(["llvm-objdump", "-d", exe], text=True)
    text = {}
    symbol, base = "", 0
    for line in listing.splitlines():
        label = re.fullmatch(r"([\da-f]+) <([^>]+)>:", line)
        if label:
            symbol, base = label[2], int(label[1], 16)
        insn = re.match(r"\s*([\da-f]+):\s+([\da-f]{8})\s", line)
        if symbol.startswith("_study_") and insn:
            key = symbol[7:], int(insn[1], 16) - base
            if key in text:
                raise ValueError(("ambiguous site", key))
            text[key] = int(insn[2], 16)
    expected = [int(word, 16) for word in words]

    def matches(image):
        hits = {(fn, pc) for fn, pc in image if
                all(image.get((fn, pc + 4*i)) == w for i, w in enumerate(expected))}
        return hits == set(SITES[name])

    if not matches(text):
        raise ValueError(("linked sites changed", name))
    # Test the extracted records only. No changed executable is produced.
    for fn, pc in SITES[name]:
        for i in range(len(words)):
            key = fn, pc + 4*i
            if matches({**text, key: text[key] ^ 1}):
                raise ValueError(("missed mismatch", name, key))


def compare(work):
    words = None
    for name, program, checks in programs():
        src, out = work/(name+".lsrk"), work/name
        src.write_text(program)
        library = out/"lib.a"
        data = subprocess.check_output([
            LASER, "build", src, "--release", "--symbol-prefix", "study_", "--prove-asm",
            "--emit-abi", out, "--static-lib", library, "--json"])
        r = json.loads(data)
        if r != json.loads((out/"selection.json").read_text()):
            raise ValueError("published report mismatch")
        [step] = r["assembly"]["selections"]
        if words is None:
            words = step["words"]
        if step["function"] != "step" or len(words) != 6 or words != step["words"]:
            raise ValueError("instruction drift")
        by_kind = Counter(x["disposition"] for x in r["portable_obligations"])
        if by_kind != +Counter(prefix_guard=8, portable=checks):
            raise ValueError((name, by_kind))
        overflow = [x for x in r["portable_obligations"] if x["site_kind"] == "arith_overflow"]
        if len(overflow) != int(checks > 0):
            raise ValueError((name, overflow))
        for x in r["portable_obligations"]:
            i = x["k_line"]
            line = program.splitlines()[i-1] if i else ""
            if x["disposition"] == "prefix_guard":
                if x["fn"] != "step" or x["site_id"] not in step["guarded_sites"]:
                    raise ValueError(x)
            elif x["site_kind"] == "arith_overflow":
                if line.strip() != "i=i-4" or "i >= 4" not in x["detail"]:
                    raise ValueError((line, x))
        if (r["checks_emitted"], r["checks_elided"], r["prefix_guards"]) != (checks, 25-checks, 2):
            raise ValueError(name)
        subprocess.run(["rustc", "+1.99.1", "--edition=2024", "-O", "-C", "target-cpu=native",
                        "-C", f"link-arg={library}", HERE/"scan.rs", "-o", work/"scan"], check=True)
        inspect(work/"scan", name, words)
        print(name, checks, "ordinary checks,", subprocess.check_output([work/"scan"], text=True).strip())


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as directory:
        compare(Path(directory))
