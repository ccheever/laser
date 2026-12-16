import json
import platform
from prices import price_test
import sys
import re
from queue import check_queue
from admit import check_admission
from pathlib import Path

from runenv import env, laser, root, d, run, commands, libs, host, rustc, parity, rust_counts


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
def count(output,kind):
    return sum(map(int,re.findall(r"(\d+) "+kind,output)))
stock_counts=dict(passed=count(stock,"passed"),ignored=count(stock,"ignored"),ignored_run_separately=count(ignored,"passed"))
print("stock",stock_counts,flush=True)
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
    ("(32+6*n)+%bytes","(32+6*n)+bytes"), ("(4+8*n)+%bytes","(4+8*n)+bytes"),
    ("size>CH_CAP","size>=CH_CAP"),("4+8*n","4+7*n"),("32+6*n","32+7*n"),
    ("dst[1]=CH_CAP","dst[1]=size"),("bytes+%pairs[i]","bytes+%1")])
settings=[]
for checked in (False,True):
    for debug in (False,True):
        run(*rustc,"oracle/price-settings.rs",*host,"-L",d,"-lstatic=q",
            "-C",f"overflow-checks={str(checked).lower()}","-C",f"debug-assertions={str(debug).lower()}",
            *(["--cfg","ch_checked"] if checked else []),"-o",d/"settings")
        answers=run(d/"settings").splitlines()
        assert len(answers)==len(lines) and bool(answers.count("panic"))==checked
        settings.append(dict(checked=checked,debug=debug,answers=answers.count("answer"),panics=answers.count("panic")))
evidence = dict(exact3=env["EXACT3_PIN"],
                compiler=env.get("K_PIN") or env["LASER_PIN"], rustc=run("rustc","--version").strip(), host=platform.platform(),
                rung1={"roots":root_proof,"packed":packed_proof,"admission":gate_proof,"worker":worker_proof,"source_and_view":port_proof,"queue":proof,"price":verify("price.lsrk")}, rung2={"roots":root_stats,"packed":packed_stats,"admission_mutations_rejected":gate_count,"worker":worker_stats,"source_and_view":port_stats,"queue":queue_stats,"price_vectors":len(lines),"price_settings":settings,
                "price_mutations_rejected":tests,"arms":["optimized","forced ASan/UBSan","Pilot"]},
                stock=stock_counts,
                rung3={"met":False,"schedule_steps":steps,"adapted_source":rust_counts["native"],"adapted_queue":rust_counts["aq"],"dependents":0}, commands=commands)
evidence["rung2"]["mutation_total"] = tests + gate_count + sum(group["mutations_rejected"] for group in (queue_stats,port_stats,worker_stats,packed_stats,root_stats))
evidence["rung2"]["laser_tests"]=parity
assert all(parity[name]==n for name,n in worker_stats["wasm"].items())
from generated import differential
evidence["generated"]=differential(d,run,rustc,env,root,libs)
Path(env["CH_EVIDENCE"]).write_text(json.dumps(evidence,indent=2)+"\n")
