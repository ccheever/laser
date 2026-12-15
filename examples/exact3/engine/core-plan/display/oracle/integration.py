"""Isolate observation and replacement. Tests and ledgers are copied verbatim."""
import hashlib
import os
from pathlib import Path
import re
import shlex
import shutil
import subprocess

PORT=Path(__file__).resolve().parent
ADAPTER=PORT/'adapter'
CRATE=Path('engine/core-plan')
CARGO=['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-core-plan']


def prepare(tree,capture):
    src=tree/CRATE/'src'
    for f in ADAPTER.glob('*.rs'):
        if not capture or f.name in ('projection.rs','frames.rs'):
            shutil.copyfile(f,src/f.name)
    if capture:
        (src/'display_bridge.rs').write_text('include!("projection.rs");\ninclude!("frames.rs");\n'+(PORT/'vector.rs').read_text()+(PORT/'trace.rs').read_text())
        scope=src/'display_scope.rs'
        body=scope.read_text().replace('pub fn display_in_scope<','fn reference_display_in_scope<')
        scope.write_text(body+(PORT/'capture.rs').read_text())
        with (src/'lib.rs').open('a') as f:
            f.write('\nmod display_bridge;\n')
    else:
        with (src/'display_bridge.rs').open('a') as f:
            f.write('\ninclude!("frames.rs");\n')
        build=src.parent/'build.rs'
        build.write_text(build.read_text().replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search=native={}",std::env::var("DISPLAY_ABI").unwrap());
    println!("cargo:rerun-if-env-changed=DISPLAY_ABI");'''))


def trial(work,cwd,label,args,entries):
    cmd=CARGO+args
    ledger=work/(label+'.tsv')
    env=dict(os.environ,EXACT_CORE_PLAN_CENSUS_OUTPUT=str(ledger))
    if label!='stock':
        env['CARGO_TARGET_DIR']=str(work/(label+'-target'))
    if label=='observe':
        env['DISPLAY_TRACE']=str(work/'trace')
    p=subprocess.run(cmd,cwd=cwd,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    s=p.stdout
    (work/(label+'.log')).write_text(s)
    row=dict(phase=label,command=shlex.join(cmd),exit=p.returncode,counts={})
    entries.append(row)
    name='exact-core-plan'
    for line in s.splitlines():
        if 'Running ' in line or 'Doc-tests' in line:
            name='exact-engine-origin' if 'exact-engine-origin' in line or 'exact_engine_origin' in line else 'exact-core-plan'
        m=re.search(r'test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored;',line)
        if m:
            counts=row['counts'].setdefault(name,dict(passed=0,failed=0,ignored=0))
            for k,v in zip(counts,m.groups()):
                counts[k]+=int(v)
    row['failures']=re.findall(r'^test (.*) \.\.\. FAILED$',s,re.M)
    row['diagnostics']=[line for line in s.splitlines() if line.startswith('census differs') or line.startswith('error[')]
    if ledger.exists():
        row.update(census_sha256=hashlib.sha256(ledger.read_bytes()).hexdigest(),census=ledger.read_text().splitlines()[:3])
    print(row,flush=True)
    if p.returncode and row['failures']!=['app_and_declared_fixture_plans']:
        print(s[-2000:],flush=True)
    return row


def integrated(rust,work,record=False):
    entries=[]
    trial(work,rust,'stock',['--test','census'],entries)
    tree=work/'rust'
    shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target','node_modules'))
    prepare(tree,True)
    observed=trial(work,tree,'observe',[],entries)
    trace=work/'trace'
    if trace.exists():
        lines=trace.read_text().splitlines()
        expected=PORT/'scope.tsv'
        distinct=''.join(s+'\n' for s in sorted(set(lines)))
        (work/'scope.tsv').write_text(distinct)
        if record:
            expected.write_text(distinct)
        observed.update(calls=len(lines),distinct=len(set(lines)),matches=expected.read_text()==distinct)
    prepare(tree,False)
    actual=trial(work,tree,'adapter',['-p','exact-engine-origin'],entries)
    actual['same_ledger']=bool(actual.get('census_sha256') and actual['census_sha256']==entries[0].get('census_sha256'))
    return entries


def verdict(entries):
    """Give additional failures precedence over a shared census failure."""
    stock, observed, adapter = entries
    issues = []
    if not observed.get("matches"):
        issues.append("scope trace differs or is missing")
    digest = stock.get("census_sha256")
    if not digest or any(e.get("census_sha256") != digest for e in entries[1:]):
        issues.append("census outputs differ or are missing")
    plan = "exact-core-plan"
    baseline = observed["counts"].get(plan)
    current = adapter["counts"].get(plan)
    if not baseline or not baseline["passed"] or baseline != current:
        issues.append(f"plan tests changed from {baseline} to {current}")
    dependent = adapter["counts"].get("exact-engine-origin")
    if not dependent or not dependent["passed"] or dependent["failed"]:
        issues.append(f"dependent results {dependent}")
    blocked = stock["failures"] == ["app_and_declared_fixture_plans"]
    for row in entries:
        if (row["failures"] != (["app_and_declared_fixture_plans"] if blocked else [])
                or row["exit"] != (101 if blocked else 0)
                or row["counts"].get(plan, {}).get("failed") != int(blocked)
                or row["diagnostics"] != stock["diagnostics"]):
            issues.append(f"{row['phase']} exit {row['exit']} failures {row['failures']} diagnostics {row['diagnostics']}")
    if issues:
        return 2, "Integration mismatch. " + ". ".join(issues)
    if blocked:
        return 1, ("Stock census blocks rung 3. Observer and adapter match stock. "
                   "No additional test failures.")
    return 0, "Integration passed."
