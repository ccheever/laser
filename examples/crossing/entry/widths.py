"""@ref LLP 0049.019.001#cost — diagnostic peers assembled outside K.

Keep the same caller and the optimized Rust control. Vary one instruction
at a time and repeat with the object order reversed. Check addresses and
all seven words, including the live test performed by control.c.
"""
import csv
import itertools
import json
from pathlib import Path
from statistics import median
import subprocess
import sys


def tool(*args):
    return subprocess.check_output(args, text=True)


def addresses(file):
    return {row[2]: int(row[0], 16)
            for row in map(str.split, tool("llvm-nm", "-n", file).splitlines())
            if len(row) == 3 and row[2].endswith("_deposit")}


def code(file, symbol):
    rows = tool("llvm-objdump", "-d", file).split(f"<{symbol}>:\n")[1].splitlines()
    return [int(row.split()[1], 16) for row in rows[:7]]


def trial(out, reverse, xor, status):
    name = f"{reverse}-{xor}{status}"
    stage = out / name
    stage.mkdir()
    asm = stage / "peer.s"
    asm.write_text(f""".text
.globl _seven_deposit
.p2align 5
_seven_deposit:
    cbz w1, Lfinish
    ldr w8, [x0]
    eor {xor}2, {xor}8, {xor}2
    str w2, [x0]
Lfinish:
    str w2, [x3]
    mov {status}0, #0
    ret
""")
    obj = stage / "peer.o"
    tool("clang", "-arch", "arm64", "-c", asm, "-o", obj)
    words = json.loads((out / "seven.json").read_text())["words"]
    if xor == "w":
        words[2] ^= 1 << 31
    if status == "w":
        words[5] ^= 1 << 31
    header = (out / "control_words.h").read_text().splitlines()
    header[-1] = "static const uint32_t seven[] = {" + ",".join(map(str, words)) + "};"
    (stage / "control_words.h").write_text("\n".join(header) + "\n")
    exe = stage / "compare"
    order = [out / "matched.o", out / "one/lib.a", out / "copy/lib.a", obj]
    if reverse:
        order.reverse()
    tool("clang", "-O3", "-mcpu=native", "-I", stage, "-I", out,
         Path(__file__).with_name("control.c"), *order, "-o", exe)
    placement = addresses(exe)
    assert code(exe, "_seven_deposit") == words
    assert (code(exe, "_rust_deposit") == words) == (xor == status == "w")
    return exe, placement


def main(out):
    with (out / "widths.csv").open("w") as f:
        writer = csv.writer(f, lineterminator="\n")
        for reverse in [0, 1]:
            layout = None
            for xor, status in itertools.product("xw", repeat=2):
                exe, pcs = trial(out, reverse, xor, status)
                if layout is None:
                    layout = pcs
                    print(reverse, {k: hex(v) for k, v in pcs.items()})
                assert layout == pcs
                times = {}
                for line in tool(exe).splitlines():
                    mixed, pair, mode, ns, value = map(int, line.split(","))
                    times[mixed, pair, mode] = ns
                for mixed in [0, 1]:
                    ratios = []
                    for pair in range(1, 33):
                        rust, peer = (times[mixed, pair, i] for i in (0, 3))
                        writer.writerow([reverse, xor, status, mixed, pair, rust, peer])
                        ratios.append(peer/rust)
                    print(reverse, xor, status, mixed, f"{median(ratios):.3f}", flush=True)


if __name__ == "__main__":
    main(Path(sys.argv[1]))
