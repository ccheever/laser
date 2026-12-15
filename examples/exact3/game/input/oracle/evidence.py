"""Summarize only completed runs. Abort on missing, failed or stale checks."""
from pathlib import Path
import json, os, platform, re
w = Path(os.environ["W"])
def log(name):
    return (w/(name+".log")).read_text()

def tests(name):
    found = re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;', log(name))
    assert found and "FAILED" not in log(name), name
    return dict(passed=sum(int(a) for a,b in found),ignored=sum(int(b) for a,b in found))

def lean(text, pattern):
    ok, total = map(int,re.search(pattern,text).groups())
    return dict(approved=ok,total=total,residual=total-ok)

for name in ["lean","lean-wasm"]:
    assert "PROVED" in log(name).splitlines()[0]
vectors = json.loads((w/"vectors.json").read_text())
a,b=map(int,re.search(r'(\d+)/(\d+) passed',log("parity")).groups())
wasm=int(log("wasm-run").split()[0])
assert a==b==wasm and a>=vectors["distinct"]
mutants = sorted(map(int,re.findall(r'^refused (\d+) ',log("mutations"),re.M)))
assert mutants and mutants==list(range(int(re.search(r'^tested (\d+)$',log("mutations"),re.M)[1])))
gen,invalid,scalars=map(int,re.search(r'generated (\d+) per entry, (\d+) malformed UTF-8, (\d+) Unicode scalars',log("generated")).groups())
assert gen>=1_000_000 and invalid>0 and scalars==0x110000-0x800
skips=re.findall(r'^refused (gi_\w+)$',log("skip"),re.M)
assert skips and len(set(skips))==len(skips)==int(re.search(r'^tested (\d+)$',log("skip"),re.M)[1])
assert tests("stock")==tests("adapter") and tests("stock-release")==tests("adapter-release")
for variant in ["delivery","surface","normal","seeded"]:
    result=tests("stock-"+variant)
    assert result==tests("overlay-"+variant) and result["passed"] and not result["ignored"]
evidence={
 "exact3_pin":os.environ["EXACT3_PIN"],
 "compiler_pin":os.environ["CHECK_PIN"],
 "host":platform.platform(),
 "rustc":os.environ["RUST_VERSION"],
 "command":"bash check.sh",
 "rungs":{
  "1":{
    "commands":["bash oracle/build.sh","laser verify input.lsrk --lean --target=native64","laser verify input.lsrk --lean --target=wasm32"],
    "verified_targets":2,
    "native64":lean(log("build"),r'(\d+)/(\d+) CheckIr sites approved')
  },
  "2":{
    "commands":["regenerate and compare base Unicode tables with oracle/unicode.rs","bash oracle/harvest.sh","bash oracle/test.sh","python3 oracle/mutate.py","oracle/quantize.rs via compile_oracle","laser build replay.lsrk --target=wasm32 --lean --release --wasm-ld-arg -zstack-size=4194304 -o check.wasm","node oracle/run.js check.wasm"],
    "stock_debug":tests("stock"),"stock_release":tests("stock-release"),
    "recorded_tests":{n:tests(n)["passed"] for n in ["fixes","input","latched","refusals","round2","travel","extra","validation"]},
    "vectors":vectors,"three_arm_tests":a,"mutations_refused":len(mutants),
    "quantizations":int(log("quantize").split()[0]),
    "wasm32_replay":lean(log("wasm-build"),r'LEAN (\d+)/(\d+)'),"wasm_tests":wasm
  },
  "3":{
    "commands":["bash oracle/integrate.sh","oracle/generated.rs against stock and adapter","python3 oracle/skip.py","cargo test --offline --locked -p exact-game-input","cargo test --offline --locked -p exact-game-arena-shooter","cargo test --offline --locked --release -p exact-game-input","rustc --test --cfg exact_input_delivery_refusals then delivery_unknown_control (stock and adapter)","rustc --test oracle/surface.rs","rustc --test oracle/delivery.rs with exact_input_delivery_refusals, with and without exact_input_seed_refusal"],
    "generated_per_entry":gen,"malformed_utf8":invalid,"unicode_scalars":scalars,"skips_refused":len(skips),
    "adapter_debug":tests("adapter"),"adapter_release":tests("adapter-release"),
    "extra_drivers":{variant:{m:tests(m+"-"+variant) for m in ["stock","overlay"]} for variant in ["surface","normal","seeded"]},
    "stock_delivery":tests("stock-delivery"),"adapter_delivery":tests("overlay-delivery"),
    "exact-game-arena-shooter":tests("dependent")
  }
 }
}
Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
print(json.dumps(evidence["rungs"]["3"],indent=2))

