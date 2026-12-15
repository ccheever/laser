import json
from audit import audit
import os
import platform
import subprocess
import sys
import tempfile
from queue import check_queue
from admit import check_admission
from pathlib import Path

env = os.environ
laser = env["LASER"]
root = Path(env["RUST_TREE"]).resolve()
tmp = tempfile.TemporaryDirectory()
d = Path(tmp.name)
commands = []


def run(*args, cwd=None, reject=False):
    cmd = list(map(str, args))
    if cmd[0]==laser and cmd[1] in ("build","verify","test") and not reject:
        audit(Path(cmd[2]).read_text())
    commands.append(" ".join(cmd).replace(laser, "$LASER").replace(str(d), "$WORK")
                    .replace(str(root), "$RUST_TREE").replace(env["CARGO_TARGET_DIR"], "$CARGO_TARGET_DIR"))
    p = subprocess.run(cmd, cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if bool(p.returncode) != reject:
        print(commands[-1], p.stdout[-4000:])
        raise RuntimeError(p.returncode)
    return p.stdout


def replay(name, code, seeds):
    src = d / (name + ".lsrk")
    src.write_text(code)
    log = run(laser, "test", src)
    print(log[-400:],flush=True)
    for old, new in seeds:
        assert code.count(old) == 1, old
        print("testing mutation",old,flush=True)
        src.write_text(code.replace(old, new))
        err = run(laser, "test", src, reject=True)
        if "FAIL" not in err:
            raise ValueError(err[-900:])
    src.write_text(code)
    return len(seeds)


def verify(src):
    v = json.loads(run(laser, "verify", src, "--lean", "--json"))
    assert v["ok"] and v["lean_certify_ok"]
    approved = v["lean_approved_sites"]
    return dict(approved=approved, residual=v["lean_total_sites"]-approved)


def price_test(lines):
    body = """pub fn test_ch_price() -> bool:
	facets no_gc, fuel
	var pairs: FixedArray[u64, 32]=fixed_new()
	var dst: FixedArray[u64, 2]=fixed_new()
"""
    for line in lines:
        tag, a, b, *pairs = line.split()
        for i, x in enumerate(pairs):
            body += f"\tpairs[{i}]={x}\n"
        body += f"\tif ch_price(pairs: pairs.as_slice().take({len(pairs)}), edit dst: dst.as_mut_slice())!={tag}: return false\n"
        body += f"\tif dst[0]!={a} or dst[1]!={b}: return false\n"
    body += """	if ch_price(pairs: pairs.as_slice().take(1), edit dst: dst.as_mut_slice())!=2: return false
	return ch_price(pairs: pairs.as_slice(), edit dst: dst.as_mut_slice().take_mut(1))==2
"""
    return Path("price.lsrk").read_text() + "\n" + body


artifacts = run("cargo","test","--release","--locked","--offline","-p","exact-collection-host",
                "--no-run","--message-format=json", cwd=root)
libs = {}
for line in artifacts.splitlines():
    if line.startswith("{"):
        entry = json.loads(line)
        for f in entry.get("filenames", []):
            if f.endswith(".rlib") and entry["profile"]["opt_level"] == "3":
                libs[entry["target"]["name"]] = Path(f)
host = ["--extern", "exact_collection_host="+str(libs["exact_collection_host"])]
env["RUSTUP_TOOLCHAIN"] = run("rustup","show","active-toolchain",cwd=root).split()[0]
rustc = ["rustc","-O","--edition=2021"]
run(laser,"build","price.lsrk","--release","--lean","--emit-abi",d/"price","--static-lib",d/"libprice.a")
if sys.argv[1:] == ["bench"]:
    env["BINDINGS"] = str(d/"price/price.rs")
    run(*rustc,"oracle/price.rs",*host,"--cfg","bench_run","-L",d,"-lstatic=price","-o",d/"bench")
    print(run(d/"bench"), end="")
    sys.exit()

cargo=["cargo","test","--release","--locked","--offline","-p","exact-collection-host"]
stock=run(*cargo,cwd=root)
assert "5 passed" in stock and "10 passed" in stock and "1 passed" in stock and "1 ignored" in stock
ignored=run(*cargo,"--test","seeds","--","--ignored",cwd=root)
assert "1 passed" in ignored
print("stock 16 passed, 1 ignored. Separate descriptor seed passed",flush=True)
gate_proof,gate_count=check_admission(d,run,laser,verify,replay)
proof,queue_stats=check_queue(d,run,rustc,host,env,root,libs,laser,verify)
from portable import portable
port_proof,port_stats,steps=portable(d,run,rustc,env,root,libs,laser,verify,replay)
from packed import packed
packed_proof,packed_stats=packed(d,run,laser,verify,replay)
from worker import worker
worker_proof,worker_stats=worker(d,run,root,env,laser,verify,replay)
from roots import roots
root_proof,root_stats=roots(d,run,laser,verify,replay)
run(*rustc,"oracle/price.rs",*host,"-o",d/"oracle")
raw = run(d/"oracle")
assert raw == Path("oracle/price.txt").read_text()
lines = raw.splitlines()
tests = replay("prices", price_test(lines), [
    ("size>CH_CAP","size>=CH_CAP"),("4+8*n","4+7*n"),("32+6*n","32+7*n"),
    ("dst[1]=CH_CAP","dst[1]=size"),("bytes+%pairs[i]","bytes+%1")])
evidence = dict(exact3="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
                compiler="dc92ac9bdf9c69cb80b57c2959c232341494323a", host=platform.platform(),
                rung1={"roots":root_proof,"packed":packed_proof,"admission":gate_proof,"worker":worker_proof,"source_and_view":port_proof,"queue":proof,"price":verify("price.lsrk")}, rung2={"roots":root_stats,"packed":packed_stats,"admission_mutations_rejected":gate_count,"worker":worker_stats,"source_and_view":port_stats,"queue":queue_stats,"price_vectors":len(lines),
                "price_mutations_rejected":tests,"arms":["optimized","forced ASan/UBSan","Pilot"]},
                stock={"passed":16,"ignored":1,"ignored_run_separately":1},
                rung3={"met":False,"schedule_steps":steps,"adapted_source":5,"adapted_queue":10,"dependents":0}, commands=commands)
evidence["rung2"]["mutation_total"] = tests + gate_count + sum(group["mutations_rejected"] for group in (queue_stats,port_stats,worker_stats,packed_stats,root_stats))
evidence["rung2"]["laser_tests"] = dict(roots=root_stats["tests"],packed=1,admission=3, queue=queue_stats["traces"]+4, price=1, **worker_stats["wasm"])
Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
