import json, platform, re, shlex, sys
from stage import *

laser=os.environ['LASER']
work.mkdir(parents=True,exist_ok=True)
ev=dict(exact3_pin=os.environ['EXACT3_PIN'],compiler_pin=os.environ['K_PIN'],
        rustc_version=subprocess.check_output(['rustc','--version'],text=True).strip(),
        host=platform.platform(),rungs={'1':[], '2':[], '3':[]},failed_steps=[])
def run(rung,cmd,expect=False,cwd=work,env=None):
    args=list(map(str,cmd))
    name=shlex.join(args).replace(laser,'$LASER').replace(str(work),'$WORK').replace(str(rust),'$RUST_TREE')
    print(name)
    if args[:2]==[laser,'test'] and not os.getenv('SDKROOT'):
        # ld64.lld cannot read arm64e.x1 stubs in the macOS 27 SDK.
        compatible=sorted(Path('/Library/Developer/CommandLineTools/SDKs').glob('MacOSX26*.sdk'))
        if compatible:
            env=dict(os.environ,SDKROOT=str(compatible[0]))
            ev['laser_test_sdk']=compatible[0].name
    r=subprocess.run(args,cwd=cwd,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    t=r.stdout
    entry=dict(command=name,exit=r.returncode)
    ev['rungs'][str(rung)].append(entry)
    m=re.search(r'LEAN (?:CHECKED \(.*?ms, )?(\d+)/(\d+)',t)
    if m: entry.update(approved=int(m[1]),residual=int(m[2])-int(m[1]))
    m=re.search(r'(\d+)/(\d+) passed \(Native',t)
    if m: entry.update(passed=int(m[1]),tests=int(m[2]))
    if expect: entry['refused']=bool(r.returncode and 'FAIL test_cli_' in t and m)
    if (not entry['refused'] if expect else r.returncode!=0):
        ev['failed_steps'].append(name)
        entry['output']=t[-2000:].replace(str(work),'$WORK')
        print(entry['output'])
        raise SystemExit(1)
    return t
def lit(h):
    return 'b"'+''.join('\\x'+h[i:i+2] for i in range(0,len(h),2))+'"'
def main():
    snap=sorted(Path('../../../base/snapshot').iterdir())[-1]
    for file in Path('vendor/base').glob('*.lsrk'):
        assert file.read_bytes()==(snap/file.name).read_bytes()
        print(file.name,snap.name)
        shutil.copy(file,work)
    ev['base']=snap.name
    original=(rust/'contract/cli/src/forma_contract.rs').read_text()
    body=original[original.index('pub(crate) fn string_literal'):].split('\n}')[0]+'\n}\n'
    inputs=original.split('for s in [')[1].split('] {')[0]
    (work/'literal.rs').write_text(body+'const INPUTS: &[&str]=&['+inputs+'];\n')
    shutil.copy(here/'harvest.rs',work)
    run(2,['rustc','--edition=2024','-O','harvest.rs'])
    data=run(2,['./harvest'])
    vectors=here/'vectors.tsv'
    if '--record' in sys.argv: vectors.write_text(data)
    assert vectors.read_text()==data
    tests=''
    for i,line in enumerate(data.splitlines()):
        s,v=line.split('\t')
        size=len(v)//2
        tests+=f'''pub fn test_cli_fe_quote_{i}() -> bool:
	var dst: FixedArray[u8, {size}]=fixed_new()
	if cli_string_literal(s: {lit(s)}, edit dst: dst.as_mut_slice())!={size}: return false
	if not dst.as_slice().eq_at(0, {lit(v)}): return false
	for j in 0..<{size}:
		if cli_string_literal(s: {lit(s)}, edit dst: dst.as_mut_slice().take_mut(j))!=-1: return false
	return true
'''
    ev['literal_vectors']=len(data.splitlines())
    tests+='''pub fn test_cli_fe_encoding() -> bool:
	var dst: FixedArray[u8, 9]=fixed_new()
	return cli_string_literal(s: b"\\xff", edit dst: dst.as_mut_slice())==-2
'''
    import collect, suites
    complete=not any(option in sys.argv for option in ['--group','--reuse','bench'])
    if complete:
        reference=suites.stock()
        ev['rungs']['3'].append(dict(label='stock',**reference))
        if reference['exit']: ev['failed_steps'].append('stock package and dependent')
    if '--reuse' not in sys.argv and 'bench' not in sys.argv:
        ev['captured_cases']=collect.collect()
        ev['capture_command']=shlex.join(collect.suite)
    if 'bench' in sys.argv:
        rows=(here/'operations.jsonl').read_text().splitlines()
    else:
        ev['calls'],rows=collect.inputs()
    ev['unique_ops']=len(rows)
    vectors=here/'operations.jsonl'
    if '--record' in sys.argv: vectors.write_text('\n'.join(rows)+'\n')
    assert vectors.read_text().splitlines()==rows
    tests+=collect.op_tests(rows,lit)
    source='\n'.join(Path(x).read_text() for x in Path('sources.txt').read_text().splitlines())
    (work/'forma_edit.lsrk').write_text(source)
    (work/'replay.lsrk').write_text(source+'\n'+tests)
    print(run(1,[laser,'build','forma_edit.lsrk','--lean','--release','--emit-abi','abi','--static-lib','libforma_edit.a'])[-400:])
    if 'bench' in sys.argv:
        shutil.copy(here/'bench.rs',work)
        run(2,['rustc','--edition=2024','-Awarnings','-O','bench.rs','-L','native=.','-l','static=forma_edit'])
        print(run(2,['./bench']))
        # A fresh parent avoids including the compiler in the high-water mark.
        probe='import resource,subprocess;subprocess.run(["./bench"],stdout=subprocess.DEVNULL,check=True);print(resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)'
        print('Paired process max RSS (bytes on macOS, KiB on Linux)',run(2,[sys.executable,'-c',probe]).strip())
        return
    import small
    small.make()
    run(2,['rustc','--edition=2024','-Awarnings','-O','small.rs','-L','native=.','-l','static=forma_edit'])
    answers,count=run(2,['./small','sweep']).rsplit('sweep ',1)
    ev['generated_cases']=int(count)
    import op_sweep
    run(2,op_sweep.make())
    op_result=run(2,['./op_sweep'])
    counts=re.fullmatch(r'(\d+) accepted, (\d+) refused\s*',op_result)
    assert counts and int(counts[1])+int(counts[2])==1_000_000
    ev['operation_sweep']=dict(accepted=int(counts[1]),refused=int(counts[2]),seed='684cdcf7')
    vectors=here/'small.tsv'
    if '--record' in sys.argv: vectors.write_text(answers)
    assert vectors.read_text()==answers
    ev['small_vectors']=len(answers.splitlines())
    tests+=small.tests(answers,lit)
    param=(work/'params.jsonl').read_text()
    vectors=here/'params.jsonl'
    if '--record' in sys.argv: vectors.write_text(param)
    assert vectors.read_text()==param
    tests+=collect.param_tests(param.splitlines(),lit)
    ev['parameter_vectors']=len(param.splitlines())
    split=(work/'split.jsonl').read_text()
    vectors=here/'split.jsonl'
    if '--record' in sys.argv: vectors.write_text(split)
    assert vectors.read_text()==split
    tests+=collect.param_tests(split.splitlines(),lit).replace('test_cli_fe_param_', 'test_cli_fe_split_').replace('cli_line_of(', 'cli_split(')
    ev['split_vectors']=len(split.splitlines())
    history=(work/'history.jsonl').read_text()
    vectors=here/'history.jsonl'
    if '--record' in sys.argv: vectors.write_text(history)
    assert vectors.read_text()==history
    tests+=collect.history_tests(history.splitlines(),lit)
    ev['history_vectors']=len(history.splitlines())
    rows_data=(work/'rows.jsonl').read_text()
    vectors=here/'rows.jsonl'
    if '--record' in sys.argv: vectors.write_text(rows_data)
    assert vectors.read_text()==rows_data
    tests+=collect.row_tests(rows_data.splitlines(),lit)
    ev['row_vectors']=len(rows_data.splitlines())
    state_data=(work/'state.jsonl').read_text()
    vectors=here/'state.jsonl'
    if '--record' in sys.argv: vectors.write_text(state_data)
    assert vectors.read_text()==state_data
    tests+=collect.state_tests(state_data.splitlines(),lit)
    req=(work/'requests.jsonl').read_text()
    vectors=here/'requests.jsonl'
    if '--record' in sys.argv: vectors.write_text(req)
    assert vectors.read_text()==req
    tests+=collect.request_tests(req.splitlines(),lit)
    ev['request_vectors']=len(req.splitlines())
    selection=(work/'selection.jsonl').read_text()
    vectors=here/'selection.jsonl'
    if '--record' in sys.argv: vectors.write_text(selection)
    assert vectors.read_text()==selection
    tests+=collect.selection_tests(selection.splitlines(),lit)
    ev['selection_vectors']=len(selection.splitlines())
    tests+=(here/'guards.lsrk').read_text()
    ev['state_vectors']=len(state_data.splitlines())
    (work/'replay.lsrk').write_text(source+'\n'+tests)
    print(run(2,[laser,'test','replay.lsrk'])[-250:])
    import verify
    ev['wasm_cases']=verify.wasm(source,tests,run)
    ev['mutants']=verify.mutations(source,tests,run)
    if '--reuse' not in sys.argv:
        import install
        install.install()
        env=dict(os.environ,CARGO_TARGET_DIR=str(tree/'target'),TMPDIR=str(work.parent.parent/'forma-fixtures'),FE_LIB=str(work))
        result=run(3,collect.suite,cwd=tree,env=env)
        passed=re.findall(r'^test (forma_\w+::\w+) \.\.\. ok$',result,re.M)
        assert sorted(passed)==sorted(ev['captured_cases'])
        ev['rungs']['3'][-1]['passed']=len(passed)
        print('adapted',len(passed))
        if complete:
            results=suites.adapted(reference)
            for key in ('forma','adapted'):
                ev['rungs']['3'].append(dict(label=key,**results[key]))
                if results[key]['exit']: ev['failed_steps'].append(key)
            ev['comparison']={k:v for k,v in results.items() if k not in ['stock','forma','adapted']}
            if ev['failed_steps']:raise SystemExit(1)
try:
    main()
except BaseException as error:
    if not ev['failed_steps']: ev['failed_steps'].append(repr(error))
    raise
finally:
    if 'bench' not in sys.argv and '--reuse' not in sys.argv: Path('evidence.json').write_text(json.dumps(ev,indent=2)+'\n')
