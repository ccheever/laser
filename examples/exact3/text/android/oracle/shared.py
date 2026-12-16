"""Check the published sibling import with the production session and JNI owners."""
import csv, hashlib, json, os, platform, re, shutil, sys
from pathlib import Path
import fixtures, source
from gate import out, laser, run, test

module = Path('shared/android_shaper.lsrk')
caller = Path('shared/android_shaper_test.lsrk')
driver = Path('oracle/shared_client.lsrk')
sample = Path('shared/mutations.tsv')
vectors = Path('oracle/fixtures.jsonl')

def joined():
    imports, body = caller.read_text().split('\n', 1)
    # The harvest omits trailing zeros. Restore the full declared run length.
    rows = map(json.loads, vectors.read_text().splitlines())
    wire, = (data + [0]*(n-len(data)) for op,n,data,expected in rows
             if op==0 and n==90 and expected[:2]==[1108344832,72])
    return (imports+'\n'+source.native_owner()+source.join('jni/bridge')+body+'\n'+
            driver.read_text().replace('TA_RUST_RUN', fixtures.literal(wire)))

def wasm(path):
    binary = out/'import.wasm'
    run(laser, 'build', path, '--target=wasm32', '--release', '--lean', '-o', binary)
    names = re.findall(r'^pub fn (test_ta_\w+)\(', path.read_text(), re.M)
    n = int(run('node', Path('oracle/shared.mjs').resolve(), binary, *names))
    assert n==len(names) and n>0
    return n

def mutation_sample():
    lines = module.read_text().splitlines()
    with sample.open() as f:
        cases = list(csv.DictReader(f, delimiter='\t'))
    assert len(cases)==40
    for row in cases:
        assert row['file']==str(module) and row['result']=='refused'
        assert lines[int(row['line'])-1].strip()==row['source']
        assert row['was'] in row['source']
    return dict(refused=len(cases), command=(
        "kmutate shared/android_shaper.lsrk --root . --max 40 --jobs 2 --timeout 90 "
        "--fast 'TA_SUFFIX=quick$$ ./shared/check.sh fast' "
        "--run 'TA_SUFFIX=imp$$ ./shared/check.sh import' --out shared.tsv"))

def main():
    mode = sys.argv[1] if len(sys.argv)>1 else 'check'
    if mode not in ('fast','import','linked','check'):
        raise SystemExit('usage: shared/check.sh [fast|import|linked|all]')
    shutil.copyfile(module, out/module.name)
    if mode=='fast':
        print(wasm(caller.resolve()))
        return
    if mode=='import':
        print(test(caller.read_text()))
        return
    code = joined()
    replay = test(code)
    print(replay)
    if mode=='linked': return
    count = wasm(out/'replay.lsrk')
    assert count==replay['passed']==7
    v = json.loads(run(laser, 'verify', out/module.name, '--lean', '--json'))
    assert v['ok'] and v['lean_certify_ok']
    pin = re.search(r'git=(\w+)', run(laser, '--version'))[1]
    baseline = json.loads(Path('evidence.json').read_text())
    assert pin==baseline['compiler_pin'] and baseline['ok']
    inputs = [module, caller, driver, sample, vectors, Path('shared/check.sh'),
              Path('oracle/shared.py'), Path('oracle/shared.mjs'), Path('oracle/gate.py')]
    hashes = {str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in inputs}
    receipt = dict(compiler_pin=pin, exact3_pin=baseline['exact3_pin'], sha256=hashes,
        joined_sha256=hashlib.sha256(code.encode()).hexdigest(), approved=v['lean_approved_sites'],
        residual=v['lean_total_sites']-v['lean_approved_sites'], replay=replay, wasm=count,
        kmutate=mutation_sample(), command='./shared/check.sh', host=platform.platform())
    (out/'evidence.json').write_text(json.dumps(receipt, indent=2)+'\n')
    expected = json.loads(Path('shared/evidence.json').read_text())
    for key in ('compiler_pin','exact3_pin','sha256','joined_sha256','kmutate'):
        assert expected[key]==receipt[key], key
    print('Shared K import, owner and Wasm checks passed', out/'evidence.json')

if __name__=='__main__': main()
