"""Generate differential replays in the scratch workspace."""
import json
import os
import re
import shutil
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]/'oracle'))
from group_runner import (evidence, finish, laser, oracle, repo, run, rust,
                          rustc, wasm_replay, work)


def lit(s):
    if isinstance(s, str):
        s = s.encode()
    return 'b"' + ''.join(chr(c) if 32 <= c < 127 and c not in (34, 92)
                          else f'\\x{c:02x}' for c in s) + '"'


def grant_text(cases):
    select = 'cli_compile_error_auth_required_construct'
    grant = 'cli_auth_manifest_secret_grant'
    yield f'from "grant_text.lsrk" import {select}, {grant}, cli_mf_grant_size'
    for i, line in enumerate(cases):
        op, *row = line.split('\t')
        yield f'pub fn test_cli_grant_text_{i}() -> bool:'
        yield '\tfacets no_gc, fuel'
        if op == '0':
            name, answer = row
            size = len(answer.encode())
            yield f'\tvar dst: FixedArray[u8,{size}]=fixed_new()'
            call = f'{grant}(name: {lit(name)}, edit dst: dst.as_mut_slice()'
            yield f'\tif {call}.take_mut({size-1}))!=-1: return false'
            yield f'\tif {call})!={size}: return false'
            yield f'\treturn dst.as_slice().eq_at(0,{lit(answer)})'
        else:
            key, msg, pos = row
            yield f'\treturn {select}(id: {lit(key)}, message: {lit(msg)})=={pos}'
    yield r'''pub fn test_cli_bad_utf8() -> bool:
	facets no_gc, fuel
	var dst: FixedArray[u8,13]=fixed_new()
	if cli_mf_grant_size(size: 4294967283, capacity: 4294967295)!=4294967295: return false
	if cli_mf_grant_size(size: 4294967284, capacity: 4294967295)!=-3: return false
	if cli_auth_manifest_secret_grant(name: b"\xff", edit dst: dst.as_mut_slice())!=-2: return false
	return cli_compile_error_auth_required_construct(id: b"app-auth-required", message: b"\xff for ")==-2'''


def replay(module, generate, deps=()):
    shutil.copyfile(oracle/(module+'.rs'),work/(module+'.rs'))
    rustc(module, module, deps=deps)
    data = run(2,module+'_answers',['./'+module])
    path = (oracle/module if (oracle/module).is_dir() else oracle)/(module+'.tsv')
    if not path.exists() and os.getenv('RECORD_MANIFEST')=='1':
        path.write_text(data)
    assert data and path.read_text()==data, 'changed oracle '+module
    cases = data.rstrip('\n').split('\n')
    evidence['rungs']['2'][-1].update(cases=len(cases))
    test = module+'_test.lsrk'
    (work/test).write_text('\n'.join(generate(cases))+'\n')
    output = run(2, 'replay_'+module,[laser,'test',test,'--native-timeout-ms','3600000','--pilot-fuel','200000000','--json'])
    result = json.loads(output)
    assert result['ok'] and len(result['entries'])==1 and result['entries'][0]['status']=='complete' and result['entries'][0]['path']==test
    assert result['passed'] == (work/test).read_text().count('pub fn test_cli_') > 0
    evidence['rungs']['2'][-1].update(passed=result['passed'], arms=['native','asan/ubsan','pilot'])
    wasm_replay(module+'_wasm',[module])


def build(module):
    src = module+'.lsrk'
    run(1, 'verify_'+module,[laser,'verify',src,'--lean'])
    output=run(1, 'build_'+module,[laser,'build',src,'--release','--lean','--symbol-prefix','cli_mf_',
                           '--emit-abi','abi','--static-lib','lib'+module+'.a'])
    # Single-module output reports the certificate count on a separate line.
    step=evidence['rungs']['1'][-1]
    if 'approved' not in step:
        count=re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual',output)
        assert count and int(count[1])+int(count[3])==int(count[2])
        step.update(approved=int(count[1]),residual=int(count[3]))



def entries(cases):
    yield 'from "entries.lsrk" import cli_manifest_query'
    yield '''fn cli_mf_replay(op: u32, s, platform, lang, wanted: Slice[u8]) -> bool:
	facets no_gc, fuel
	var b: FixedArray[u8,8192]=fixed_new()
	var d: FixedArray[u8,8192]=fixed_new()
	let n=cli_manifest_query(op:, s:, platform:, lang:, env: b"", present: false, edit b: b.as_mut_slice(), edit d: d.as_mut_slice())
	return n==as_i64(wanted.len) and d.as_slice().eq_at(0,wanted)
'''
    for i, line in enumerate(cases):
        op, encoded, result = line.split('\t')
        op, platform, lang = op.split(":")
        answer = json.loads(result)
        assert max(len(encoded.encode()),len(answer.encode()))<=8192
        yield f'pub fn test_cli_entry_{i}() -> bool:'
        yield '\tfacets no_gc, fuel'
        yield f'\treturn cli_mf_replay(op: {op}, s: {lit(encoded)}, platform: {lit(platform)}, lang: {lit(lang)}, wanted: {lit(answer)})'
    yield '''pub fn test_cli_entry_capacity() -> bool:
	facets no_gc, fuel
	var b: FixedArray[u8,2]=fixed_new()
	var d: FixedArray[u8,2]=fixed_new()
	if cli_manifest_query(op: 1, s: b"{}", platform: b"", lang: b"", env: b"", present: false, edit b: b.as_mut_slice().take_mut(1), edit d: d.as_mut_slice())!=-1: return false
	if cli_manifest_query(op: 1, s: b"{}", platform: b"", lang: b"", env: b"", present: false, edit b: b.as_mut_slice(), edit d: d.as_mut_slice().take_mut(1))!=-1: return false
	return cli_manifest_query(op: 1, s: b"{}", platform: b"", lang: b"", env: b"", present: false, edit b: b.as_mut_slice(), edit d: d.as_mut_slice())==2'''


def stage():
    from private import methods
    methods(rust,work)
    for path in (repo.parent/'paths/exports.lsrk',repo.parent/'paths/workspace_policy.lsrk',
                 repo.parent/'vendor/plan/entry.lsrk'):
        shutil.copyfile(path,work/path.name)
    from grdeps import grants
    grants(repo.parent/'vendor',work)
    modules = (repo/'order').read_text().split()
    imports, body = [], []
    for module in modules:
        for line in (work/(module+'.lsrk')).read_text().splitlines():
            (imports if line.startswith('from ') else body).append(line)
        body.append('')
    (work/'entries.lsrk').write_text('\n'.join(imports+body))


def group(ready=None):
    evidence['compiler'] = run(1,'compiler',[laser,'--version']).strip()
    assert evidence['compiler_pin'] in evidence['compiler']
    evidence['rustc_version'] = run(2,'rustc',['rustc','--version'],cwd=rust).strip()
    assert evidence['rustc_version'].split()[1] == re.search(r'channel = "(.*?)"',(rust/'rust-toolchain.toml').read_text())[1]
    for path in [repo.parent/'shared/shared.lsrk', *repo.glob('*.lsrk'),
                 *(repo.parent/'vendor/base').glob('*.lsrk')]:
        shutil.copyfile(path,work/path.name)
    build('grant_text')
    run(2,'cargo',['cargo','build','--offline','--locked','--release','-p','contract','--lib',
                   '--message-format=json'],cwd=rust)
    if sys.argv[1:]==['bench']:
        shutil.copyfile(oracle/'bench.rs',work/'bench.rs')
        rustc('bench','bench','-Lnative=.','-lstatic=grant_text')
        output = run(2,'timings',['./bench'])
        print(output)
        (repo/'bench.txt').write_text(output)
        return
    replay('grant_text',grant_text)
    from audit_gate import before_audit
    before_audit()
    from samples_local import audit_module
    audit_module('grant_text')
    if sys.argv[1:]==["--grant"]: return
    stage()
    table = run(2,"schema_data",["python3",oracle/"schema_data.py"])
    assert table == (repo/"schema_data.lsrk").read_text()
    from native import frames
    for path in (oracle/"compare.rs",oracle/"native.py",repo/"order"):
        shutil.copyfile(path, work/path.name)
    here=Path.cwd()
    os.chdir(work)
    frames(oracle/"entries/entries.tsv")
    os.chdir(here)
    run(2,"native_cases",["python3","native.py"])
    build('entries')
    from extras import extras
    extras(build)
    if ready: ready.set()
    replay('entries',entries,('serde_json','contract_syntax','serde','exact_data_seam'))
    shutil.copyfile(oracle/"generated.rs",work/"generated.rs")
    rustc("entries","generated","--cfg","sweep","-Lnative=.","-lstatic=entries","-lstatic=grant_text",deps=("serde_json","contract_syntax","serde","exact_data_seam"))
    output=run(2,"generated",["./generated"])
    counts=re.findall(r'(\d+) (?:JSON inputs|inspections|secret grants|construct offsets|widgets|activities|watches)',output)
    assert counts==['1000000']*7
    evidence["rungs"]["2"][-1].update(summary=output.strip(),seed=0x82213647)
    from mutations import sweep
    sweep()

def main():
    if sys.argv[1:]:
        return group()
    # Stock Cargo and the group comparison use disjoint scratch directories.
    # The shared runner limits both jobs together to four worker slots.
    from concurrent.futures import ThreadPoolExecutor
    from threading import Event
    from integrate import integrate
    ready=Event()
    stop=Event()
    def await_bindings():
        ready.wait()
        if stop.is_set(): raise RuntimeError("group build failed")
    with ThreadPoolExecutor(max_workers=1) as pool:
        suite=pool.submit(integrate,await_bindings)
        try:
            group(ready)
        finally:
            if not ready.is_set():
                stop.set()
                ready.set()
        suite.result()


if sys.argv[1:]==["bench"]:
    main()
else:
    finish(main)
