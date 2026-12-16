"""Only count completed suites, successful ABI calls, and replayed inputs."""
import csv, json, os, platform, re, subprocess, sys
from collections import defaultdict
from pathlib import Path

src = Path(os.environ["src"])
extra = "--product" in sys.argv
def read(name):
    return Path(name).read_text()

def counts(name):
    fields = read(name).split()
    assert fields and len(fields)%2 == 0
    return dict(zip(fields[::2], map(int, fields[1::2])))

def suite(name, command):
    log = read(name+".log")
    results = {}
    for line in log.splitlines():
        if "Running unittests " in line or "Doc-tests " in line:
            package = "exact-apple-session" if "exact_apple_session" in line else "exact-text-coretext"
        elif name.startswith(("reference","dynamic","selected")):
            package = "exact-apple-session"
        elif name in ("measurements", "products"):
            package = "exact-text-coretext"
        match = re.search(r"test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;", line)
        if match:
            tally = results.setdefault(package,dict(passed=0,failed=0,ignored=0))
            for key,n in zip(tally,match.groups()):
                tally[key] += int(n)
    failures = sorted(re.findall(r"^test (.*?) \.\.\. FAILED$",log,re.M))
    messages = [x[x.index('apple/native-views/'):] if 'apple/native-views/' in x else x.strip()
                for x in log.splitlines() if re.search(r'^(?:error\[|assertion failed: exact_session_open|assertion .+session creation in app must succeed)|^Swift has |contains process state:|^ *(?:left|right): \[\("src/ffi',x)]
    return dict(command=command,exit=int(read(name+".status")),results=results,
                failures=failures,diagnostics=messages)

def observed():
    cases=defaultdict(set)
    for f in ["calls.tsv","measurements.tsv"] + (["dynamic.tsv","selected.tsv"] if extra else []):
        for line in read(f).splitlines():
            binary,case,symbol=line.split("\t")
            if case!="main":
                cases[binary,case].add(symbol)
    Path("cases.tsv").write_text("binary\tcase\tcompleted_calls\n"+''.join(
        f'{bin}\t{case}\t{" ".join(sorted(calls))}\n' for (bin,case),calls in sorted(cases.items())))
    required=set((src/"oracle/required.txt").read_text().split())
    calls=set().union(*cases.values())
    def audit(actual):
        return required.issubset(actual)
    refused = sum(not audit(calls-{symbol}) for symbol in required)
    # Check every named input in the ledger against the *stock* test list.
    expected=defaultdict(set)
    binary=None
    for line in read("stock.log").splitlines():
        if "Running " in line or "Doc-tests " in line:
            target=re.search(r"Running tests/(\w+)\.rs ",line)
            binary=target[1] if target else None
        case=re.match(r"test (\S+) \.\.\. (?:ok|FAILED|ignored)",line)
        if case and binary:
            expected[binary].add(case[1])
    replayed={}
    incomplete=[]
    for row in ledger:
        if row['status']!='replayed':
            continue
        binary=Path(row['rust_path']).stem
        names=expected[binary]
        replayed[binary]=len(names)
        if not names: incomplete.append(binary)
        incomplete.extend(f'{binary}/{n}' for n in sorted(names) if not cases.get((binary,n)))
    return dict(replayed=replayed,incomplete=incomplete,named_threads=len(cases),completed=sorted(calls),missing=sorted(required-calls),
                stock_refused=not audit(set()),omission_controls=refused,
                passed=not incomplete and bool(required) and audit(calls) and refused==len(required))

ledger=list(csv.DictReader((src/'coverage.csv').read_text().splitlines()))
assert len({r["rust_path"] for r in ledger})==len(ledger)==26
rungs={n:sum(int(row['rung'])==n for row in ledger) for n in range(5)}
a,b=map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved',read('build.log')).groups())
t=json.loads(read('tests.json'))
mutants=json.loads(read('mutations.json'))
assert t['ok'] and t['passed']>len(mutants) and set(t['arms'])=={'native-o3','native-asan-ubsan','pilot'}
result=dict(coverage=rungs,compiler=os.environ['LASER_PIN'],rust=os.environ['EXACT3_PIN'],
            host=platform.platform(),rustc=subprocess.check_output(['rustc','--version'],text=True).strip() if '--apple' in sys.argv or '--tables' in sys.argv else None,
            lean=dict(command="laser build ct.lsrk --release --lean --emit-abi . --static-lib libct.a",approved=a,residual=b-a),
            owner=dict(command='laser build ct.lsrk --owner CtSession --release --lean --emit-abi . --static-lib libct.a',module=read('session.log').strip(),linked=read('owner.log').strip()),
            replay=dict(command='bash oracle/replay.sh mutations',ordinary=t['passed']-len(mutants),
                        refused=len(mutants),mutations=mutants,**t),
            oracle='Apple only, skipped',integration='Apple only, skipped')
failed=False
if extra:
    shared=json.loads(read('shared/client.json'))
    sa,sb=map(int,re.search(r'LEAN (\d+)/(\d+)',read('shared/client-build.log')).groups())
    result["shared"]=dict(command='bash oracle/shared.sh',client=shared,approved=sa,residual=sb-sa)
    assert shared["ok"] and shared["passed"]>0 and not shared["entry_errors"]
    wa,wb=map(int,re.search(r'LEAN (\d+)/(\d+)',read('wasm.log')).groups())
    result['wasm']=dict(command='bash oracle/wasm.sh',passed=int(read('wasm-count')),approved=wa,residual=wb-wa)
    assert result['wasm']['passed']==t['passed']
    assert json.loads(read('wasm-seeds.json'))==mutants
if '--apple' in sys.argv:
    if extra:
        result['shared']['draw']=dict(command='bash oracle/apple_draw.sh',**counts('shared/draw.log'))
        assert result['shared']['draw']['draw_glyphs']>0
    result['oracle']=dict(command='cargo build --offline --locked --release -p exact-text-coretext and oracle/{record.rs,tables.sh,scalars.sh}',
                          text=counts('record.log'),tables=counts('tables.log'),shaping=counts('scalars.log'))
    cmd='cargo test --offline --locked --no-fail-fast -p exact-text-coretext -p exact-apple-session --features exact-apple-session/tier2-text'
    stock=suite('stock',cmd)
    mixed=suite('integrated','bash oracle/integrate.sh')
    measures=suite('measurements','cargo test --offline --locked --no-fail-fast --release -p exact-text-coretext --test audit_s0 --test cost --test spike -- --ignored --nocapture')
    products=suite('products','bash oracle/products.sh')
    audit=observed()
    same=all(stock[k]==mixed[k] for k in ('results','failures','diagnostics'))
    result['integration']=dict(command='bash oracle/suites.sh',stock=stock,mixed=mixed,
                               measurements=measures,products=products,same_as_stock=same,calls=audit)
    failed=not audit['passed'] or not same or any(x['exit'] or not x['results'] for x in [stock,mixed,measures,products])
    if extra:
        result["remaining"]=list(csv.DictReader(read("remaining.tsv").splitlines(),delimiter="\t"))
        result["faces"]=dict(command="bash oracle/faces.sh",**counts("faces.log"))
        bypass=json.loads(read("bypass.json"))
        result["bypass"]=dict(command="python3 oracle/bypass.py",**bypass)
        failed=failed or not bypass['passed']
        names=sorted(set(row.split("\t")[2] for row in read("catalogue.tsv").splitlines()))
        control={'ct_invalidate','ct_remember','ct_resolved','ct_stack','ct_visual','ct_retention','ct_train'}
        result['catalogue']=dict(command='python3 oracle/catalogue.py',**counts('catalogue.log'),
                                 calls=names,missing=sorted(control-set(names)))
        failed=failed or bool(control-set(names)) or result['catalogue']['custom_fallback']!=result['catalogue']['reference']
        products={x:suite(x,'bash oracle/dependent.sh '+x) for x in ['dynamic','reference','dynamic-boot','reference-boot']}
        product_passed=all(x['results'] and not x['exit'] for x in products.values())
        products["completed_calls"]=sorted(set(row.split("\t")[2] for row in read("dynamic.tsv").splitlines()))
        result["dynamic_product"]=products
        runs={x:suite(x,'bash oracle/selected.sh '+x) for x in ['selected-stock','selected']}
        called=defaultdict(set)
        for line in read('selected.tsv').splitlines():
            binary,case,symbol=line.split('\t')
            called[case].add(symbol)
        expected=set(re.findall(r'#\[test\]\s+fn (\w+)\(', (Path(os.environ['RUST_TREE'])/'apple/tests/window_abi_1212.rs').read_text()))
        both=bool(expected) and all(x['results'].get('exact-apple-session',{}).get('passed')==len(expected) and not x['exit'] for x in runs.values())
        runs['calls']={k:sorted(v) for k,v in sorted(called.items())}
        runs['passed']=both and set(called)==expected and all('ct_shape' in row and 'ct_face_plan' in row for row in called.values())
        result['plan_specific_product']=runs
        failed=failed or not product_passed or not products["completed_calls"] or not runs["passed"]
    print('Compared stock and mixed suites',same,'missing calls',audit['missing'])
    result['passed']=not failed
    result['rust_comparison']='Apple and portable'
    status=int(failed)
else:
    # A portable run cannot satisfy the Apple integration gate. Never
    # infer a comparison from files left in a reused scratch directory.
    compared='--tables' in sys.argv
    result['passed']=False
    result['status']='incomplete'
    result['rust_comparison']='raw OpenType tables only' if compared else 'none'
    result['oracle']=dict(command='bash oracle/tables.sh portable',tables=counts('tables.log')) if compared else 'not run'
    result['integration']='not run (requires Apple Core Text)'
    status=2
Path('evidence.json').write_text(json.dumps(result,indent=2)+'\n')
print('Run evidence',Path('evidence.json').resolve())
raise SystemExit(status)
