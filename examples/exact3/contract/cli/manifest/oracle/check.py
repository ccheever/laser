"""Generate differential replays in the scratch workspace."""
import json
import os
import re
import shutil
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]/'oracle'))
from group_runner import (audit, evidence, finish, laser, oracle, repo, run, rust,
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
	if cli_mf_grant_size(4294967283)!=4294967295: return false
	if cli_mf_grant_size(4294967284)!=-3: return false
	if cli_auth_manifest_secret_grant(name: b"\xff", edit dst: dst.as_mut_slice())!=-2: return false
	return cli_compile_error_auth_required_construct(id: b"app-auth-required", message: b"\xff for ")==-2'''


def replay(module, generate, deps=()):
    shutil.copyfile(oracle/(module+'.rs'),work/(module+'.rs'))
    rustc(module, module, deps=deps)
    data = run(2,module+'_answers',['./'+module])
    path = oracle/(module+'.tsv')
    if not path.exists() and os.getenv('RECORD_MANIFEST')=='1':
        path.write_text(data)
    assert data and path.read_text()==data, 'changed oracle '+module
    cases = data.splitlines()
    evidence['rungs']['2'][-1].update(cases=len(cases))
    test = module+'_test.lsrk'
    (work/test).write_text('\n'.join(generate(cases))+'\n')
    output = run(2, 'replay_'+module,[laser,'test',test,'--json'])
    result = json.loads(output)
    assert result['ok'] and len(result['entries'])==1 and result['entries'][0]['status']=='complete'
    assert result['passed'] == (work/test).read_text().count('pub fn test_cli_') > 0
    evidence['rungs']['2'][-1].update(passed=result['passed'], arms=['native','asan/ubsan','pilot'])
    wasm_replay(module+'_wasm',[module])


def build(module):
    src = module+'.lsrk'
    run(1, 'verify_'+module,[laser,'verify',src,'--lean'])
    run(1, 'build_'+module,[laser,'build',src,'--release','--lean','--symbol-prefix','cli_mf_',
                           '--emit-abi','abi','--static-lib','lib'+module+'.a'])


def main():
    evidence['compiler'] = run(1,'compiler',[laser,'--version']).strip()
    assert evidence['compiler_pin'] in evidence['compiler']
    evidence['rustc_version'] = run(2,'rustc',['rustc','--version'],cwd=rust).strip()
    assert evidence['rustc_version'].split()[1] == re.search(r'channel = "(.*?)"',(rust/'rust-toolchain.toml').read_text())[1]
    for path in [repo.parent/'shared.lsrk', *repo.glob('*.lsrk'),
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
    audit('grant_text')


if sys.argv[1:]==["bench"]:
    main()
else:
    finish(main)
