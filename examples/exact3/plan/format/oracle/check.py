"""Reproduce the symbol and format observations with the pinned stock library."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import subprocess
import sys
import tempfile

root=Path(__file__).resolve().parents[2]
sys.path.insert(0,str(root/'codec/oracle'))
from source import source

env=os.environ
src=root/'format'
oracle=src/'oracle'
work=Path(tempfile.mkdtemp(prefix='plan_format_',dir=env['TMPDIR']))
print(work,flush=True)
laser=env['LASER']
rust=Path(env['RUST_TREE'])
rustc=env['PLAN_RUSTC']
target=Path(env['CARGO_TARGET_DIR'])/'release'
binary=Path(shutil.which(laser))
sha=lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
evidence=dict(host=platform.platform(),rungs={'1':[],'2':[]},files={},
              compiler_pin=env['K_PIN'],compiler_sha256=sha(binary),
              rustc=env['PLAN_TOOLCHAIN'],exact3_pin=env['EXACT3_PIN'])

def run(*cmd,cwd=work,rung=2,negative=False,raw=False):
    label=shlex.join(list(map(str,cmd)))
    for folder,key in [(work,'WORK'),(root,'PLAN_SRC'),(target.parent,'CARGO_TARGET_DIR'),
                       (laser,'LASER'),(rustc,'PLAN_RUSTC')]:
        label=label.replace(str(folder),'$'+key)
    print(label,flush=True)
    p=subprocess.run(cmd,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.PIPE if raw else subprocess.STDOUT,text=not raw)
    row=dict(command=label,cwd=str(cwd).replace(str(work),"$WORK").replace(str(rust),"$RUST_TREE"),exit=p.returncode)
    evidence['rungs'][str(rung)].append(row)
    if raw:
        assert p.returncode==0,p.stderr
        return p.stdout
    if bool(p.returncode)!=negative:
        (work/'failure.log').write_text(p.stdout)
        raise RuntimeError(p.stdout[-1800:])
    if '--json' in cmd:
        info=json.loads(p.stdout)
        if 'arms' in info:
            assert set(info['arms'])=={'native-o3','native-asan-ubsan','pilot'}
            assert bool(info['failed'])==negative and (negative or info['passed']>0)
            assert info["fuel_exhausted"]==0
            row.update({k:info[k] for k in ["passed","failed","arms","pilot_fuel","fuel_exhausted"]})
        else:
            assert info['lean_certify_ok'] and info['verification_mode']=='lean4'
            row.update(approved=info['lean_approved_sites'],sites=info['lean_total_sites'],
                       residual=len(info['lean_residuals']))
    return p.stdout

def test(name,body,mutations=()):
    for suffix,before,after in [('',None,None),*mutations]:
        file=name+suffix+'.lsrk'
        if suffix:
            assert body.count(before)==1,before
        (work/file).write_text(body.replace(before,after) if suffix else body)
        run(laser,'test',file,'--target=native64','--pilot-fuel','200000000',
            '--json',negative=bool(suffix))
        row=evidence['rungs']['2'][-1]
        if suffix:
            row['mutation']=[before,after]
        else:
            passed=row['passed']
    return passed

def wasm(name,expected):
    run(laser,'verify',name+'.lsrk','--target=wasm32','--lean','--json',rung=1)
    run(laser,'build',name+'.lsrk','--target=wasm32','--lean','--release','-o',name+'.wasm',rung=1)
    output=run('node',root/'oracle/storage.js',name+'.wasm',name)
    assert output.strip()==f'Wasm {name} matched {expected}',output
    evidence['rungs']['2'][-1]['passed']=int(output.split()[-1])

def symbols():
    output=run('env','CARGO_PROFILE_TEST_STRIP=none','CARGO_PROFILE_TEST_DEBUG=0',
               f'CARGO_TARGET_DIR={work}/sym','cargo','test','--offline','--locked',
               '-p','exact-plan','--test','list_maxima','--test','collection',
               '--message-format=json','--','--ignored',cwd=rust)
    lines=output.splitlines()
    cases=[line for line in lines if line.startswith('test ') and line.endswith(' ... ok')]
    assert sorted(cases)==[
        'test a_plan_without_a_collection_never_reaches_selected_code ... ok',
        'test selected_collection_symbols_are_detected_by_the_link_check ... ok'],cases
    evidence['rungs']['2'][-1]['passed']=len(cases)
    records=[json.loads(line) for line in lines if line.startswith('{')]
    executables={row['target']['name']:row['executable'] for row in records if row.get('executable')}
    evidence['symbols']={}
    tables=''
    for i,name in enumerate(('list_maxima','collection')):
        data=run('nm',executables[name],raw=True)
        path=work/(name+'.nm')
        path.write_bytes(data)
        evidence['symbols'][name]=dict(bytes=len(data),sha256=sha(path))
        tables+=f"""
pub fn test_plan_symbols_{name}() -> bool:
	facets no_gc, fuel
	return plan_has_collection_code({literal(data)})=={i}
"""
    impl=source('',('plan_has_collection_code',))
    (work/'symbols.lsrk').write_text(impl)
    run(laser,'verify','symbols.lsrk','--target=native64','--lean','--json',rung=1)
    run(laser,'build','symbols.lsrk','--target=native64','--lean','--release',
        '--static-lib','libsymbols.a','--emit-abi','symbolsabi',rung=1)
    env['SYMBOL_BINDINGS']=str(work/'symbolsabi/symbols.rs')
    run(rustc,'--edition=2021','-O','-Cpanic=abort',oracle/'symbols.rs',
        '-L.','-lstatic=symbols','-o','compare')
    counts=json.loads(run('./compare'))
    assert sum(counts)>=1_000_000 and len(counts)==4 and min(counts)>0
    evidence['generated']=dict(zip(['absent','selected','missing','utf8'],counts))
    samples=(work/'symbols.bin').read_bytes()
    evidence['sample_sha256']=sha(work/'symbols.bin')
    suite=impl+'\nconst PLAN_SYMBOLS_GENERATED: Slice[u8]='+literal(samples)+'\n'
    suite+=(oracle/'samples.lsrk').read_text()
    test('samples',suite,[
        ('_utf8','return 3','return 0'),
        ('_codec','return 2','return 0'),
        ('_match','if codec and selected','if codec or selected'),
        ('_generated','symbols.len-i>=20','symbols.len-i>20'),
        ('_selected','symbols.len-i>=22','symbols.len-i>22'),
        ('_absent','if not codec: return 2\n\treturn 0','if not codec: return 2\n\treturn 1')])
    wasm('linked',test('linked',suite+tables))
    evidence['files']['plan/tests/support/collection_symbols.rs']=2

def fixtures():
    """Replay every remaining observation of the three test files on three arms."""
    import gzip
    from fixtures import build
    output=run('cargo','test','--offline','--locked','--release','-p','exact-plan',
               '--test','format','--test','query','--test','list_maxima',cwd=rust)
    passed=[int(n) for n in re.findall(r'test result: ok\. (\d+) passed',output)]
    assert sorted(passed)==[2,5,32],passed
    evidence['rungs']['2'][-1]['passed']=sum(passed)
    run('python3',root/'oracle/format_inputs.py','format')
    inputs=work/'format-inputs'
    report=json.loads((inputs/'report.json').read_text())
    pinned=json.loads((root/'oracle/fixture_hashes.json').read_text())
    for group in ('format','query','list_maxima'):
        assert report[group]==pinned['fixtures'][group],group
    schema=json.loads(gzip.decompress((root/'schema/inputs/format.json.gz').read_bytes()))
    body,ledger,counts=build(inputs,schema)
    assert counts==EXPECTED_COUNTS,counts
    for name,seen in ledger.items():
        assert sum(seen.values())>0,name
    evidence['fixtures']=dict(counts=counts,ledger=ledger)
    passed=test('fixtures',body,[
        ('_count','return n<=PLAN_MAX_COUNT and n<=remaining','return n<PLAN_MAX_COUNT and n<=remaining'),
        ('_jump','let target=labels.at(patch.label)-1','let target=labels.at(patch.label)'),
        ('_utf8','return base_validate(tail.take(len))==as_u64(len)','return true'),
        ('_finite','if not plan_values_finite(bits):','if false:'),
        ('_tag','x: as_u64(tag), y: 0)\n\treturn plan_values_bad()','x: 0, y: 0)\n\treturn plan_values_bad()'),
        ('_depth','if frames.len>PLAN_MAX_VALUE_DEPTH:','if frames.len>PLAN_MAX_VALUE_DEPTH*2:'),
        ('_record','if kind.wire==6 and range.len!=span.len: return 3','if false: return 3'),
        ('_limit','if limit>0 and span.len>limit: return 2','if limit>0 and span.len>limit+1: return 2'),
        ('_maximum','\treturn r.maximum\n','\treturn r.maximum+1\n'),
        ('_digest','const PLAN_FORMAT_DIGEST: u64=11213387992989169662','const PLAN_FORMAT_DIGEST: u64=11213387992989169663'),
        ('_sha','(w15 >> 3)','(w15 >> 4)'),
        ('_range','if not plan_code_fit(span: c, limit: data.len):','if false:')])
    assert passed==EXPECTED_TESTS,passed
    for path in ('plan/tests/format.rs','plan/tests/query.rs','plan/tests/list_maxima.rs'):
        evidence['files'][path]=2

EXPECTED_TESTS=30
EXPECTED_COUNTS={'count': 3, 'value': 199, 'jump': 1, 'digest': 1, 'read_value': 3073, 'conforms': 5,
                 'check_code': 3, 'maximum': 3, 'shape': 3, 'arity': 3, 'sha': 4, 'query_clear': 2, 'query_invalid': 1}

from replay import literal
symbols()
fixtures()
assert evidence['compiler_sha256']==sha(binary)
assert evidence['compiler_pin']==(Path(env['KPORT'])/'compiler-pin').read_text().strip()
evidence['ok']=True
(src/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
