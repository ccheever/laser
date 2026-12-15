"""Only summarize completed checks. A missing log, callback or seed is fatal."""
import csv,hashlib,json,os,platform,re,subprocess as sp
from pathlib import Path
import build,native,suite

def pin(name):
    path=Path(os.environ.get("KPORT","."))/(name+"-pin")
    ref=path.read_text().strip() if path.is_file() else os.environ[name.upper()+"_PIN"]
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
    approved,total,residual=map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual',(api/'abi/api.rs').read_text()).groups())
    assert approved+residual==total
    parity=json.loads((tests/'suite.json').read_text())
    refused=[]
    for name in Path("order").read_text().splitlines():
        if name.startswith("vendor/"): continue
        tsv=mutations/(name+'.tsv')
        with tsv.open() as f: rows=list(csv.DictReader(f,delimiter='\t'))
        assert rows and all(r["result"]=="refused" for r in rows),rows
        for r in rows:
            assert Path(r["file"]).read_text().splitlines()[int(r["line"])-1].strip()==r["source"]
            refused.append({k:r[k] for k in ("file","line","was","became")})
    exact=native.summary(integration)
    assert '1 failed' in (integration/'no-k/result').read_text()
    probes={}
    for name in ['forecast','endpoints','ledger']:
        observed=(oracle/(name+'.txt')).read_bytes()
        assert observed==Path('oracle',name+'.txt').read_bytes()
        probes[name]=len(observed.splitlines())
    result=dict(**tools,
        rung1=dict(command="laser build api.lsrk --release --lean --emit-abi abi --static-lib libmount.a",
                   approved=approved,total=total,residual=residual,
                   source_sha256=hashlib.sha256(build.api().encode()).hexdigest()),
        rung2=dict(commands=["cargo build --offline --locked --release --message-format=json -p exact-game-mount",
                   "rustc --edition=2021 -O oracle/{forecast,endpoints,ledger}.rs with Cargo artifacts",
                   "laser verify suite.lsrk --lean --json","laser test suite.lsrk",
                   "laser build suite.lsrk --target=wasm32 --release --lean with test exports, node oracle/run.mjs",
                   "kmutate FILE.lsrk --root . --max 1 --seed 1 --run 'python3 -B oracle/seeds.py MODULE'"],
                   stock_vectors=probes,**parity,seeded=len(refused),refused=refused),
        rung3=dict(commands=["cargo test --offline --locked -p exact-game-mount",
                   "cargo test --offline --locked -p exact-game-hosted",
                   "cargo test --offline --locked -p exact-game-mount --test mutations the_holder_returns -- --ignored",
                   "rustc --test drive.rs with instrumented script (separate driver)",
                   "rustc --cfg exact_game_two_contacts --test drive.rs with matching library",
                   "rustc --test drive.rs with gm_step bypassed"],
                   stock_and_adapter=exact,bypass_refused=1,
                   fixture="Greybox without native-window or Apple exports in both workspaces",
                   excluded="ignored production_mutations_are_refused rewrites stock Rust bodies"))
    print(json.dumps(result,indent=2))
    Path('evidence.json').write_text(json.dumps(result,indent=2)+'\n')
