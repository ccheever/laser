"""Specialized versus direct calls with 1, 4 and 16 error encodings. Run on Apple Silicon. LLP 0068.022.005."""
import re
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
LASER = HERE.parents[1] / "laser.py"


def program(count, direct):
    text = (HERE / "journal.lsrr").read_text()
    common, service = text.split("fn model(")
    model, rest = ("fn model(" + service).split("fn replace(")
    client, use = ("fn replace(" + rest).split("pub fn replay(")
    if direct:
        client = client.replace(", step: fn(Store, u32, u32) -> Store", "").replace("step(", "model(")
        use = use.replace("cut, kept, model)", "cut, kept)")
    else:
        common += client
    for i in range(count):
        block = model + (client if direct else "") + "pub fn replay(" + use
        if i:
            # Different wire errors for each provider, with each provider's own laws.
            names = "model|replay|recovered|retry" + ("|replace" if direct else "")
            block = re.sub(rf"\b({names})\b", rf"\g<1>_{i}", block)
            block = re.sub(r"(fault == |d.fail = )([123])\b", lambda m: m[1] + str(4 * i + int(m[2])), block)
        common += block + "\n"
    return common


def timed(*args):
    start = time.perf_counter()
    run = subprocess.run([sys.executable, "-B", LASER, *args], capture_output=True, text=True, timeout=180)
    ms = round(1000 * (time.perf_counter() - start))
    if run.returncode:
        raise RuntimeError((run.stdout + run.stderr)[-1200:])
    return ms, run.stdout + run.stderr


def compare(folder, count):
    source, lib = folder / "journal.lsrr", folder / "journal.dylib"
    build, checks, code = [[], []], [[], []], [None, None]
    for pair in range(4):
        for direct in [pair % 2, 1 - pair % 2]:
            source.write_text(program(count, direct))
            ms, _ = timed("build", source, "--whole", "-o", lib)
            build[direct].append(ms)
            dump = subprocess.check_output(["objdump", "-d", lib], text=True)
            words = re.findall(r"^\s*[0-9a-f]+:\s+([0-9a-f]{8})\s+", dump, re.M)
            assert words and not re.search(r"\b(?:blr|br)\s+x", dump)
            assert code[direct] is None or words == code[direct]
            code[direct] = words
            ms, output = timed("check", source, "--seconds", "10")
            assert len(re.findall(r"^(?:recovered|retry)(?:_\d+)?: proved", output, re.M)) == 2 * count, output[-500:]
            checks[direct].append(ms)
    for i, kind in enumerate(["specialized", "direct"]):
        print(count, kind, len(code[i]) * 4, "bytes", build[i], checks[i], "ms, medians after warmup",
              statistics.median(build[i][1:]), statistics.median(checks[i][1:]), flush=True)
    print("same instruction words:", code[0] == code[1], flush=True)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        for n in (1, 4, 16):
            compare(Path(tmp), n)
