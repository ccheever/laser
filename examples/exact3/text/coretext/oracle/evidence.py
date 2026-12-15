"""Only count completed suites, successful ABI calls, and replayed inputs."""
import json, os, platform, re, subprocess
from collections import defaultdict
from pathlib import Path

src = Path(os.environ["src"])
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
        elif name in ("measurements", "products"):
            package = "exact-text-coretext"
        match = re.search(r"test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;", line)
        if match:
            tally = results.setdefault(package,dict(passed=0,failed=0,ignored=0))
            for key,n in zip(tally,match.groups()):
                tally[key] += int(n)
    failures = sorted(re.findall(r"^test (.*?) \.\.\. FAILED$",log,re.M))
    messages = [x[x.index('apple/native-views/'):] if 'apple/native-views/' in x else x.strip()
                for x in log.splitlines() if re.search(r'^Swift has |contains process state:|^ *(?:left|right): \[\("src/ffi',x)]
    return dict(command=command,exit=int(read(name+".status")),results=results,
                failures=failures,diagnostics=messages)

def observed():
    cases=defaultdict(set)
    for f in ["calls.tsv","measurements.tsv"]:
        for line in read(f).splitlines():
            binary,case,symbol=line.split("\t")
            if case!="main":
                cases[binary,case].add(symbol)
    (src/"oracle/cases.tsv").write_text("binary\tcase\tcompleted_calls\n"+''.join(
        f'{bin}\t{case}\t{" ".join(sorted(calls))}\n' for (bin,case),calls in sorted(cases.items())))
    required=set((src/"oracle/required.txt").read_text().split())
    calls=set().union(*cases.values())
    def audit(actual):
        return required.issubset(actual)
    refused = sum(not audit(calls-{symbol}) for symbol in required)
    return dict(named_threads=len(cases),completed=sorted(calls),missing=sorted(required-calls),
                stock_refused=not audit(set()),omission_controls=refused,
                passed=bool(required) and audit(calls) and refused==len(required))

a,b=map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved',read('build.log')).groups())
t=json.loads(read('tests.json'))
mutants=json.loads(read('mutations.json'))
assert t['ok'] and t['passed']>len(mutants) and set(t['arms'])=={'native-o3','native-asan-ubsan','pilot'}
result=dict(compiler=os.environ['LASER_PIN'],rust=os.environ['EXACT3_PIN'],
            host=platform.platform(),rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
            lean=dict(command="laser build ct.lsrk --release --lean --emit-abi . --static-lib libct.a",approved=a,residual=b-a),
            replay=dict(command='bash oracle/replay.sh mutations',ordinary=t['passed']-len(mutants),
                        refused=len(mutants),mutations=mutants,**t),
            oracle='Apple only, skipped',integration='Apple only, skipped')
failed=False
if platform.system()=='Darwin':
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
    print('Compared stock and mixed suites',same,'missing calls',audit['missing'])
result['passed']=not failed
(src/'evidence.json').write_text(json.dumps(result,indent=2)+'\n')
raise SystemExit(int(failed))
