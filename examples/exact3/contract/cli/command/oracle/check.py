import json, os, re, shutil, sys
from pathlib import Path

sys.path.insert(0, str(Path.cwd().parent/'oracle'))
from group_runner import (repo, work, rust, oracle, evidence, run, rustc, laser,
                          wasm_replay, audit, finish)
src = rust/'contract/cli/src'
deps = ('contract_lower', 'contract_syntax', 'exact_plan', 'serde_json')


def literal(data):
    return 'b"'+''.join(chr(b) if 32 <= b <= 126 and b not in [34,92]
                        else '\\x%02x'%b for b in data)+'"'


def packed(args):
    return literal(b''.join(a.encode()+b'\0' for a in args))


def build(name):
    run(1,'verify_'+name,[laser,'verify',name+'.lsrk','--lean'])
    run(1,'build_'+name,[laser,'build',name+'.lsrk','--release','--lean',
                         '--static-lib','lib'+name+'.a','--emit-abi','abi'])


def replay(name, code):
    path = name+'_test.lsrk'
    (work/path).write_text(code)
    text=run(2,'test_'+name,[laser,'test',path,'--json'])
    report=json.loads(text)
    assert report['test_report_version']==2 and report['ok'] and not report['entry_errors']
    entry,=report['entries']
    assert Path(entry['path']).name==path and entry['status']=='complete'
    names=re.findall(r'^pub fn (test_cli_\w+)\(',code,re.M)
    assert names and [test['name'] for test in entry['tests']]==names
    assert all(test['status']=='passed' for test in entry['tests'])
    assert report['passed']==len(names)
    evidence['rungs']['2'][-1].update(passed=report['passed'],tests=len(names),status=entry['status'])
    wasm_replay(name+'_wasm',[name])


def vectors(name, output):
    path = oracle/name/'vectors.tsv'
    assert output and output==path.read_text(), name+' changed Rust observations'
    evidence['rungs']['2'][-1]['cases']=len(output.splitlines())


def options():
    original = (src/'build.rs').read_text()
    test = original.split('mod options_tests {')[1]
    cases = [json.loads(s) for s in re.findall(r'args\(&(\[[^]]+\])\)',test)]
    assert len(cases)==test.count('args(&')
    cases.extend([[],[''],['a'],['-'],['a','b'],['--json'],['-o','-'],['a','--map'],
                  ['--entry','card','-o','o','--stdin','a'],
                  ['--entry','card','-o','o','--surface','gui','a'],
                  ['a','--stdin','--stdin-as','x'],['a','--stdin-as','x','--stdin'],
                  ['a','--json','--errors-only','--map','--stdin-as','ap','--dev',
                   '--skip-typecheck','--dep-root','d','--target','web','-o','o']])
    for word in '--json --errors-only --map --stdin --dev --skip-typecheck'.split():
        cases += [['a',word,'-o','o'],['a',word,word,'-o','o','--dev']]
    for flag in ['--dep-root','--stdin-as','--target','--surface','--entry','-o']:
        pair = [flag,{'--target':'ios','--surface':'gui'}.get(flag,'v')]
        prefix = ['a','-o','o'] if flag=='--entry' else ['a']
        cases += [prefix+[flag],prefix+pair,prefix+pair+pair,prefix+[flag,'-bad']]
    for t in 'ios tvos macos android web linux windows bad'.split():
        cases.append(['--target',t,'a'])
    for p in 'gui terminal bad'.split():
        cases.append(['--surface',p,'a'])
    (work/'args.json').write_text(json.dumps(cases))
    (work/'build').mkdir(exist_ok=True)
    (work/'build.rs').write_text(original+'\n'+(oracle/'observe.rs').read_text())
    shutil.copyfile(src/'build/ts.rs', work/'build/ts.rs')
    main = (src/'main.rs').read_text()
    helpers = main[main.index('fn surface_warnings('):main.rindex('}',0,main.index('fn tests('))+1]
    (work/'options.rs').write_text((oracle/'options.rs').read_text()+'\n'+helpers)
    rustc('options','options','-L','native=.','-l','static=options',deps=deps)
    if 'bench' in sys.argv:
        print(run(2,'bench',['./options','bench']))
        return
    output = run(2,'options_vectors',['./options'])
    vectors('options',output)
    code = 'from "options.lsrk" import cli_build_options, cli_arg_end\n'
    for n,row in enumerate(output.splitlines()):
        args,expected = map(json.loads,row.split('\t'))
        code += f'pub fn test_cli_options_{n}() -> bool:\n\tvar dst: FixedArray[u32,8]=fixed_new()\n'
        code += f'\tlet status=cli_build_options(args: {packed(args)}, edit dst: dst.as_mut_slice())\n'
        code += '\treturn status=='+('0' if expected else '2')
        for i,v in enumerate(expected or [0]*8):
            code += f' and dst[{i}]=={v}'
        code+='\n'
    replay('options',code+(oracle/'options/tests.in').read_text())
    text = run(2,'generated',['./options','generated'])
    count,_,ok,_=text.split()
    assert int(count)>=1000000 and 0<int(ok)<int(count)
    evidence['rungs']['2'][-1].update(cases=int(count),accepted=int(ok))


def main():
    version = run(1,'rustc',['rustc','--version']).strip()
    assert version.split()[1] in (rust/'rust-toolchain.toml').read_text()
    evidence['rustc_version'] = version
    latest = max((repo.parents[2]/'base/snapshot').glob('[0-9]*'))
    for p in (repo/'vendor/base').glob('*.lsrk'):
        assert p.read_bytes()==(latest/p.name).read_bytes()
        print(p.name,latest.name)
        shutil.copy(p,work)
    for p in (repo/'vendor/plan').glob('*.lsrk'):
        assert p.read_bytes()==(repo.parents[2]/'plan/shared'/p.name).read_bytes()
        print(p.name,'plan/shared')
        shutil.copy(p,work)
    for p in [repo.parent/'shared/shared.lsrk', *repo.glob('*.lsrk')]:
        shutil.copy(p,work)
    build('options')
    run(2,'cargo',['cargo','build','--offline','--locked','--release','-p','contract',
                   '--bin','contract','--lib','--message-format=json'],cwd=rust)
    options()
    if "bench" not in sys.argv:
        from audits import sweep, accelerated
        from verification import verify
        verify(build,replay,vectors,literal,packed)
        from typescript import ts
        ts(build,replay,vectors,literal,src,deps)
        from path_cases import candidates
        candidates(build,replay,vectors,literal,src)
        from request_replay import requests
        requests(build,replay,vectors,literal)
        from reply_replay import replies
        replies(build,replay,vectors,literal)
        from flow import flow
        from dispatch import dispatch
        from controls import controls
        from vocabulary import vocabulary
        flow(build,replay,vectors,literal,packed,src,deps)
        dispatch(build,replay,vectors,literal,packed,src,deps)
        controls()
        vocabulary()
        sweep("options")
        sweep("verify")
        for module in ('ts','usage','build_flow','dispatch','ts_path','ts_request','ts_reply'):
            accelerated(module)
        from integration import suites
        suites()


if __name__=='__main__':
    if 'bench' in sys.argv:
        main()
    else:
        finish(main)
