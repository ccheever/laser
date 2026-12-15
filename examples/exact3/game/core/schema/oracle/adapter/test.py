import os, subprocess, re, sys, json
from pathlib import Path
from calls import instrument, compare_readers, result_controls, require, negative, skip_entries, registry, engine, rows

work = Path.cwd()
pin=json.loads((Path(os.environ["RUST_TREE"])/"package.json").read_text())["packageManager"].split("@")[-1]
pinned=Path.home()/(".bun-"+pin)/"bin"
if (pinned/"bun").exists():
    os.environ["PATH"]=str(pinned)+os.pathsep+os.environ["PATH"]
subprocess.run([sys.executable, Path(__file__).with_name('overlay.py')],check=True)
os.environ.update(RUST_TEST_THREADS="4",SCHEMA_ABI=instrument(),CARGO_TARGET_DIR=str(work/'target'),
    CARGO_BUILD_BUILD_DIR=str(work/'build'), CARGO_PROFILE_DEV_DEBUG='0', RUSTFLAGS='-Lnative='+str(work))
os.environ.pop("SCHEMA_TEST_SKIP_ROWS",None)
os.environ.pop("SCHEMA_SKIP_CALL",None)
os.environ.pop("SCHEMA_ALTER",None)
os.environ.pop("SCHEMA_TEST_DISCARD_ROWS",None)
counts = {}
observed = {}
controls = {}
effects = result_controls(work/"integrated/game")
print("Result changes and discard control passed",flush=True)
# Registration::read_rows is outside the core and Drift default suites.
# Exercise its public API in a separate executable in this same workspace.
command = ["cargo","run","--offline","--locked","-p","exact-game-core","--example","schema_limits"]
stock = Path("stock.log").read_text()
derived = {"gc_engine_derived_capability_invalidate"}
for skip in [False, True]:
    env = os.environ.copy()
    if skip:
        env["SCHEMA_TEST_SKIP_ROWS"]="1"
    probe = subprocess.run(command, cwd=work/'integrated/game', env=env, text=True,
                           stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    Path("limits-"+str(skip)+".log").write_text(probe.stderr+probe.stdout)
    if probe.returncode:
        print(probe.stderr[-2000:])
        probe.check_returncode()
    assert probe.stdout==stock
    if skip:
        controls["rows_only"]=negative(probe.stderr,{"gc_registration_plan_rows"})
    else:
        observed["limits"]=require(probe.stderr,rows|derived)
        controls["limits"]=skip_entries(probe.stderr,rows|derived,command,work/'integrated/game')
custom = compare_readers(command, work/"integrated/game")
controls["stock_rust"]=negative(stock, rows|registry|engine)
print("Integrated limits and Rust fallback controls passed", flush=True)
for crate in ['exact-game-core','exact-game-drift']:
    path = work/(crate+'.log')
    # Keep test progress on stdout separate from binding markers on stderr.
    # Otherwise a concurrent test can splice its name into a caller name.
    trace = work/(crate+'-calls.log')
    with path.open('w') as log, trace.open('w') as marks:
        proc = subprocess.run(['cargo','test','--offline','--locked','--no-fail-fast','-p',crate],
            cwd=work/'integrated/game',stdout=log,stderr=marks)
    text = path.read_text()
    calls = trace.read_text()
    if proc.returncode:
        print(calls[-2000:],text[-3500:])
        sys.exit(1)
    required = (registry | (engine-derived)) if crate=="exact-game-core" else {"gc_schema_new"}
    observed[crate] = require(calls,required)
    controls[crate]=skip_entries(calls,required,None,work/"integrated/game"/("core" if crate=="exact-game-core" else "fixtures/drift"))
    matches = re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;',text)
    assert matches
    counts[crate] = dict(passed=sum(int(p) for p,_ in matches),ignored=sum(int(i) for _,i in matches))
    print(crate, counts[crate],flush=True)
Path("calls.json").write_text(json.dumps(dict(observed=observed, refused=controls,effects=effects,custom=custom)))
Path('integration.json').write_text(json.dumps(counts))
