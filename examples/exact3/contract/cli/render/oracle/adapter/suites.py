"""Run the full original and adapted suites, including tests after an abort."""
from collections import Counter
import json
import os
from pathlib import Path
import re
import shlex
import subprocess
import sys

cli = Path(__file__).resolve().parents[3]
target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
work = target/'contract-check'
adapter = work/'driver/oracle/adapter'
tree = work/'tree'
rust = Path(os.environ['RUST_TREE']).resolve()
fixtures = target.parent/'contract-fixtures'
fixtures.mkdir(exist_ok=True)
os.environ.update(TMPDIR=str(fixtures), CARGO_TARGET_DIR=str(tree/'target'))
cargo = ['cargo','test','--offline','--locked','--no-fail-fast','-p','contract']
steps = []
failed = []


def clean(text):
    for path, label in [(work,'$WORK'),(cli,'$CLI'),(rust,'$RUST_TREE'),(fixtures,'$FIXTURES')]:
        text = text.replace(str(path),label)
    return text


def run(name, args, cwd=tree):
    print(name,flush=True)
    result = subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (work/(name+'.log')).write_bytes(result.stdout)
    text = result.stdout.decode(errors='replace')
    command = clean(shlex.join(map(str,args)))
    step = dict(name=name,command=command,cwd=clean(str(cwd)),exit=result.returncode)
    steps.append(step)
    if result.returncode:
        step['error'] = clean(text[-600:])
        # Cargo also exits 101 on build errors. Defer only actual test failures
        # to the name comparison, preserving the exit and output either way.
        if args[0]!='cargo' or not test_failure(result.returncode,text):
            failed.append(name)
    return text


def test_failure(code, text):
    errors = re.findall(r'^error: (.*)$',text,re.M)
    return (code==101 and bool(errors)
            and all(re.match(r'(?:test failed, to rerun pass |[0-9]+ targets? failed:$)',s)
                    for s in errors)
            and (any(s=='FAILED' for _,s in results(text)) or 'SIGABRT' in text))


def results(text):
    return re.findall(r'^test (\S+)(?: - should panic)? \.\.\. (ok|FAILED|ignored)\b',text,re.M)


def inventory():
    required = set()
    for module, path in [('excerpt::tests','src/excerpt.rs'),('diff::tests','src/diff.rs'),
                         ('fmt','tests/it/fmt.rs'),('unsaved','tests/it/unsaved.rs'),
                         ('fmt::origin_collections','../tests/origin_collections.rs')]:
        content = (rust/'contract/cli'/path).read_text()
        names = re.findall(r'(?m)^\s*#\[test\]\s*fn (\w+)\(',content)
        assert names
        required.update(module+'::'+name for name in names)
    return required


def recover(name, text):
    # The macOS debug build can abort inside a test with its own thread
    # stack. Preserve that result and give each later test a chance to run.
    match = re.search(r'Running tests/it/main.rs \((.+?)\)\n(.*?)(?=^ +Running |\Z)',text,re.S|re.M)
    assert match, 'missing it binary'
    if 'test result:' in match[2]:
        return [], []
    assert 'SIGABRT' in match[2] and 'error: test failed' in match[2], 'incomplete Cargo output'
    listing = run(name+'_list',[tree/match[1],'--list'])
    names = set(re.findall(r'^(\S+): test$',listing,re.M))
    seen = {n for n,_ in results(match[2])}
    assert names and seen <= names
    pending = sorted(names-seen)
    extra, aborted = [], []
    batch = 0
    while pending:
        batch += 1
        portion = pending[:180]
        output = run(name+'_remaining_'+str(batch),cargo+['--test','it','--','--test-threads=1',
                                                            '--exact',*portion])
        observed = results(output)
        done = {n for n,_ in observed}
        assert done <= set(portion)
        extra.extend(observed)
        if 'test result:' not in output:
            # A single worker prints the running name before entering the test.
            assert 'SIGABRT' in output, 'unidentified termination'
            running = re.findall(r'^test (\S+)(?: - should panic)? \.\.\. ',output,re.M)
            assert running and running[-1] in portion and running[-1] not in done
            aborted.append(running[-1])
            done.add(running[-1])
        assert done, 'no progress in remaining tests'
        pending = [n for n in pending if n not in done]
    assert len(seen)+len(extra)+len(aborted)==len(names)
    return extra,aborted


def counts(rows):
    values = Counter(status for _,status in rows)
    return dict(passed=values['ok'],failed=values['FAILED'],ignored=values['ignored'])


def outcomes(text, extra=(), aborted=()):
    # Qualify names with the target. Different test binaries can repeat a name.
    parts = re.split(r'^ +(?:Running (.+?) \(.*\)|Doc-tests (\S+))\n',text,flags=re.M)
    assert len(parts)>1
    table = {}
    for target, doc, chunk in zip(parts[1::3],parts[2::3],parts[3::3]):
        target = target or 'doc '+doc
        rows = results(chunk)
        if target=='tests/it/main.rs':
            rows.extend(extra)
            rows.extend((name,'aborted') for name in aborted)
        else:
            assert 'test result:' in chunk, target
        counts = re.findall(r'^running (\d+) tests?$',chunk,re.M)
        assert counts==[str(len(rows))], (target,counts,len(rows))
        for name,status in rows:
            key = target+'::'+name
            assert key not in table, key
            table[key] = status
    return table


def compare(reference, adapted):
    def bad(table):
        return {status+' '+name for name,status in table.items() if status!='ok'}

    stock = bad(reference)
    port = bad(adapted)
    return dict(only_in_adapter=sorted(port-stock),only_in_stock=sorted(stock-port),
                missing=sorted(reference.keys()-adapted.keys()),
                unexpected=sorted(adapted.keys()-reference.keys()))


def regressed(delta):
    return any(delta[key] for key in ('only_in_adapter','missing','unexpected'))


def suite(stage, required):
    run(stage,['python3',adapter/'integrate.py',stage,'render'],work)
    if steps[-1]['exit']:
        raise RuntimeError(steps[-1]['error'])
    if stage=='install':
        os.environ.update(CLI_WORK=str(work),RUSTC_WRAPPER=str(adapter/'compiler.py'),
                          RUSTDOCFLAGS=f"-L dependency={work} --extern cli_k={work}/libcli_k.rlib")
    name = 'reference_suite' if stage=='stock' else 'adapter_suite'
    # Run CPU growth tests without competing worker threads in the same binary.
    text = run(name,cargo+['-p','exact-agent-mcp','--','--test-threads=1'])
    entry = steps[-1]
    primary, dep = re.split(r'(?=^ +Running unittests src/lib.rs \(.*exact[-_]agent[-_]mcp)',
                            text,maxsplit=1,flags=re.M)
    extra,aborted = recover(name,primary)
    if ('SIGABRT' in primary)!=bool(aborted):
        failed.append(name+'_unresolved_abort')
    rows = results(primary)+extra
    dependent = results(dep)
    contract = outcomes(primary,extra,aborted)
    agent = outcomes(dep)
    missing = required-{n for n,s in rows if s=='ok'}
    errors = sorted(n for n,s in contract.items() if s=='FAILED')
    entry.update(contract=counts(rows),aborted=aborted,completed_after_abort=len(extra),
                 missing_cases=sorted(missing),failures=errors,required_passed=len(required-missing))
    entry['exact-agent-mcp'] = counts(dependent)
    if not missing:
        assert len([n for n,s in rows if n in required and s=='ok'])==len(required)
    print(name,entry['contract'],aborted,entry['exact-agent-mcp'],flush=True)
    if missing or not dependent or any(s!='ok' for s in agent.values()):
        failed.append(name+'_incomplete')
    return contract | {'exact-agent-mcp/'+key:value for key,value in agent.items()}


def main():
    required = inventory()
    reference = suite('stock',required)
    adapted = suite('install',required)
    delta = compare(reference,adapted)
    if regressed(delta):
        failed.append('integration_delta')
    print('integration delta',delta)
    return dict(required_cases=sorted(required),integration_groups=['render'],
                integration_delta=delta)


if __name__=='__main__':
    data = {}
    try:
        data.update(main())
    except Exception as exc:
        failed.append(clean(str(exc)))
        raise
    finally:
        data.update(steps=steps,failed_steps=failed)
        (work/'render-suites.json').write_text(json.dumps(data,indent=2)+'\n')
    if failed:
        sys.exit(1)
