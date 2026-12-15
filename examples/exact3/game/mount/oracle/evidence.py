"""Only summarize completed checks. A missing log, callback or seed is fatal."""
import hashlib,json,os,platform,re,subprocess as sp
from pathlib import Path
import build,native,suite,seeds,inventory

def pin(name):
    ref=os.environ["EXACT3_PIN"] if name=="exact3" else (os.environ.get("K_PIN") or os.environ["LASER_PIN"])
    assert re.fullmatch("[0-9a-f]{40}",ref)
    return ref

def versions():
    return dict(host=platform.platform(),rustc=sp.check_output(["rustc","--version"],text=True).strip(),
                compiler=pin("compiler"),exact3=pin("exact3"),
                binary_sha256=hashlib.sha256(Path(os.environ["LASER"]).read_bytes()).hexdigest())

def record(api,tests,mutations,integration,oracle,tools):
    assert tools==versions()
    assert (api/"api.lsrk").read_text()==build.api()
    assert (tests/"suite.lsrk").read_text()==suite.source()
    approved,total=map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean,',(api/'abi/api.rs').read_text()).groups())
    assert 0<=approved<=total
    residual=total-approved
    parity=json.loads((tests/'suite.json').read_text())
    refused=[]
    equivalent=[]
    for name in Path("order").read_text().splitlines():
        if name.startswith("vendor/"): continue
        for r in seeds.results(mutations,name):
            item={k:r[k] for k in ("file","line","was","became")}
            if r["result"]=="refused":
                refused.append(item)
            else:
                equivalent.append(dict(**item,reason=r["reason"]))
    exact=native.summary(integration)
    assert '1 failed' in (integration/'no-k/result').read_text()
    probes={}
    for name in ['forecast','endpoints','ledger']:
        observed=(oracle/(name+'.txt')).read_bytes()
        assert observed==Path('oracle',name+'.txt').read_bytes()
        probes[name]=len(observed.splitlines())
    result=dict(**tools,coverage=inventory.check(),
        rung1=dict(command="laser build api.lsrk --release --lean --emit-abi abi --static-lib libmount.a",
                   approved=approved,total=total,residual=residual,
                   source_sha256=hashlib.sha256(build.api().encode()).hexdigest()),
        rung2=dict(commands=["cargo build --offline --locked --release --message-format=json -p exact-game-mount",
                   "rustc --edition=2021 -O oracle/{forecast,endpoints,ledger}.rs with Cargo artifacts",
                   "laser verify suite.lsrk --lean --json","laser test suite.lsrk",
                   "laser build suite.lsrk --target=wasm32 --release --lean with test exports, node oracle/run.mjs",
                   "kmutate FILE.lsrk --root . --max 40 --seed 1 --run 'mutation-pilot SOURCES CASES' (oracle/seeds.py)"],
                   stock_vectors=probes,**parity,seeded=len(refused)+len(equivalent),refused=len(refused),equivalent=equivalent,
                   refused_by_file={name:sum(r["file"]==name for r in refused) for name in sorted({r["file"] for r in refused})},
                   mutations_sha256=hashlib.sha256(json.dumps(refused,sort_keys=True).encode()).hexdigest()),
        rung3=dict(commands=["cargo test --offline --locked -p exact-game-mount",
                   "cargo test --offline --locked -p exact-game-hosted",
                   "cargo test --offline --locked -p exact-game-mount --test mutations the_holder_returns -- --ignored",
                   "rustc oracle/limits.rs with stock and adapter, comparing stdout",
                   "rustc --test drive.rs with instrumented script (separate driver)",
                   "rustc --cfg exact_game_two_contacts --test drive.rs with matching library",
                   "rustc --test drive.rs with gm_step bypassed",
                   "rustc oracle/limits.rs with Rust substitutions for wall_time and poll_by",
                   "stock and adapter unit probes against oracle/review.txt"],
                   stock_and_adapter=exact,bypass_refused=1,
                   fixture="Headless Greybox, unused winit and x11rb edges removed from scratch graph",
                   excluded="ignored production_mutations_are_refused rewrites stock Rust bodies"))
    print(json.dumps(result,indent=2))
    print("evidence",api/"evidence.json")
    (api/'evidence.json').write_text(json.dumps(result,indent=2)+'\n')
