"""@ref LLP 0046.044.003#pass-experiment — check K with the original limit."""
import json
import shutil
import subprocess

from live import HERE, LASER, require


def tight_cases():
    # A single bit moves exactly one row per pass. Reversing the scan
    # would propagate it faster. One fewer pass must return exhaustion.
    show = lambda xs: json.dumps(xs, separators=(",", ":"))
    for count in (1, 2, 5, 17):
        n = 4*count
        zeros = [0]*n
        for bit in (0, 63, 64, 130, 255):
            lane = bit // 64
            flag = 1 << (bit % 64)
            uses = zeros.copy()
            uses[lane] = flag
            for handler in (False, True):
                graph, edges = [], []
                for i in range(count):
                    start = len(edges)
                    target = 4*(i-1) if i else 0xffffffff
                    if handler and i:
                        edges.extend((target, bit ^ 1))
                        target = 0xffffffff
                    graph.extend((target, 0xffffffff, start, len(edges)))
                before = " ".join(map(show, [graph, edges, zeros, uses, zeros, zeros]))
                for limit in (0, count, count+1, count+2):
                    incoming = zeros.copy()
                    after = zeros.copy()
                    for i in range(min(count, limit)):
                        incoming[4*i+lane] = flag
                        if i:
                            after[4*i+lane] = flag
                    status = count+1 if limit > count else 0
                    yield f"{before} {limit} => {status} {show(incoming)} {show(after)}", min(limit, count+1)
    # Only after changes in pass two. An exception can pass the bit,
    # mask it, or select a register outside the four words.
    for graph, edges, live in [
        ([0,0xffffffff,0,0], [], True),
        ([0xffffffff,0xffffffff,0,2], [0,1], True),
        ([0xffffffff,0xffffffff,0,2], [0,0], False),
        ([0xffffffff,0xffffffff,0,2], [0,256], True),
    ]:
        before = f"{show(graph)} {show(edges)} [0,0,0,0] [1,0,0,0] [0,0,0,0] [0,0,0,0]"
        for limit in (1,2,3,4):
            passes = 3 if live else 2
            status = passes if limit >= passes else 0
            # A self-edge counts even when its selector masks this bit.
            yield f"{before} {limit} => {status} [1,0,0,0] [{int(live and limit > 1)},0,0,0]", min(limit, 3)


def native_caps(w, cases):
    # No case-dependent source changes. Run the K wrapper and the
    # uncapped K control on the same original inputs and fresh views.
    out = w / "capped"
    src = w / "capped.lsrk"
    src.write_text((HERE / "carry.lsrk").read_text() + "\n" + (HERE / "pass_limit.lsrk").read_text())
    build = json.loads(subprocess.check_output([
        LASER, "build", src, "--release", "--symbol-prefix", "bound_", "--emit-abi", out,
        "--static-lib", out / "libcapped.a", "--json"]))
    require(build["verification_mode"] == "lean4", build)
    shutil.copy(HERE / "pass_limit.rs", out)
    subprocess.run(["rustc", "--edition", "2024", "-O", "pass_limit.rs", "-L", ".",
                    "-l", "static=capped"], cwd=out, check=True)
    tight, expected = map(list, zip(*tight_cases()))
    require(len(tight) == 176, "tight cases")
    (w / "tight.cases").write_text("\n".join(tight) + "\n")
    invalid = (w / "invalid.cases").read_text().splitlines()
    require(len(invalid) == 25, "invalid cases")
    require(any(int(line.split(" => ")[0].split()[-1]) == (1 << 64)-1 for line in invalid),
            "missing invalid limit")
    data = cases + invalid + tight
    caps = subprocess.check_output([out / "pass_limit"], text=True, input="\n".join(data) + "\n")
    values = list(map(int, caps.splitlines()))
    require(len(values) == len(data), "incomplete native comparison")
    require(values[-len(tight):] == expected, "incorrect cap for chain or self-edge")
    print("native pass cap", len(cases), len(invalid), len(tight), flush=True)
    return values[:len(cases)]
