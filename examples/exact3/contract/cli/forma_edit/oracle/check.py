import json, platform, re, shlex, sys
from stage import *
import lookup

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
        compatible=compatible_sdks()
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
    if expect: entry['refused']=bool(r.returncode and re.search(r'Error: wasm status 0, first failed vector [1-9]',t))
    if (not entry['refused'] if expect else r.returncode!=0):
        ev['failed_steps'].append(name)
        entry['output']=t[-2000:].replace(str(work),'$WORK')
        print(entry['output'])
        raise SystemExit(1)
    return t
from replay import lit, quotes, seam_tests
def main():
    import vendor
    ev['base']=vendor.verify_base()
    print('Verified base snapshot',ev['base'])
    for file in Path('vendor/base').glob('*.lsrk'):shutil.copy(file,work)
    vendor.stage_syntax(work)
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
    tests=quotes(data)
    ev['literal_vectors']=len(data.splitlines())
    import collect, suites, runtime
    suites.check_classifier()
    complete=not any(option in sys.argv for option in ['--group','--reuse','bench'])
    if complete:
        import audit
        previous,_=audit.cached()
        files=[n for n in Path('sources.txt').read_text().splitlines() if previous.get(n)!=audit.fingerprint(n)]
        ev['mutation_files']=files
    if '--reuse' not in sys.argv and 'bench' not in sys.argv:
        stage()
        stock_answers=runtime.probe(False)
        ev['captured_cases'],capture=collect.collect()
        ev['capture']=capture
        suites.check_suite(ev,'Rust capture',capture)
        ev['capture_command']=shlex.join(collect.suite)
    if 'bench' in sys.argv:
        rows=(here/'operations.jsonl').read_text().splitlines()
    else:
        ev['calls'],rows=collect.inputs()
    ev['unique_ops']=len(rows)
    vectors=here/'operations.jsonl'
    if '--record' in sys.argv: vectors.write_text('\n'.join(rows)+'\n')
    if vectors.read_text().splitlines()!=rows:
        ev['failed_steps'].append('captured operation vectors differ')
        rows=vectors.read_text().splitlines()
    tests+=collect.op_tests(rows,lit)
    source=lookup.source()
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
    ev["key_sweep"]=lookup.differential(run)
    import projection
    run(2,projection.sweep(work))
    add,remove=map(int,run(2,['./edit_sweep']).split())
    assert 0<add<1_000_000 and 0<remove<1_000_000
    ev['projected_edits']=dict(per_operation=1_000_000,add_accepted=add,remove_accepted=remove,seed='473a923e')
    import small
    small.make()
    run(2,['rustc','--edition=2024','-Awarnings','-O','small.rs','-L','native=.','-l','static=forma_edit'])
    answers,count=run(2,['./small','sweep']).rsplit('sweep ',1)
    ev['generated_cases']=int(count)
    import op_sweep, artifacts, wire_sweep
    records=artifacts.build()
    ev['artifacts_command']=shlex.join(artifacts.command)
    run(2,op_sweep.make(records))
    op_result=run(2,['./op_sweep'])
    counts=re.fullmatch(r'(\d+) accepted, (\d+) refused\s*',op_result)
    assert counts and int(counts[1])+int(counts[2])==1_000_000
    ev['operation_sweep']=dict(accepted=int(counts[1]),refused=int(counts[2]),seed='684cdcf7')
    run(2,wire_sweep.make(records))
    wire=json.loads(run(2,['./wire_sweep']))
    assert wire['iterations']==1_000_000
    names=['line_of','split','pairs','seen_files','optional','required']
    assert len(names)==len(wire['accepted'])
    wire['accepted']=dict(zip(names,wire['accepted']))
    assert all(0<n<wire['iterations'] for n in wire['accepted'].values())
    ev['wire_sweep']=dict(wire,seed='1ee7bc31',also=['files_json','invalid node','truncated node'])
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
    comments=(work/'comments.jsonl').read_text()
    vectors=here/'comments.jsonl'
    if '--record' in sys.argv: vectors.write_text(comments)
    assert vectors.read_text()==comments
    tests+=collect.comment_tests(comments.splitlines(),lit)
    ev['comment_vectors']=len(comments.splitlines())
    tests+=(here/'plan_guards.lsrk').read_text()
    tests+=seam_tests()
    tests+=(here/'guards.lsrk').read_text()
    ev['state_vectors']=len(state_data.splitlines())
    (work/'replay.lsrk').write_text(source+'\n'+tests)
    print(run(2,[laser,'test','replay.lsrk'])[-250:])
    import verify
    ev['wasm_cases']=verify.wasm(source,tests,run)
    import directed
    ev['directed']=directed.check(source,tests,run)
    ev['mutants']=len(ev['directed']['run'])
    if '--reuse' not in sys.argv:
        import install
        install.install()
        ev["adapter_controls"]=runtime.compare(stock_answers)
        assigned=suites.execute('assigned',collect.suite)
        ev['rungs']['3'].append(dict(label='assigned',**assigned))
        delta=suites.compare_logs('capture','assigned')
        suites.check_suite(ev,'assigned',assigned,delta,capture)
        ev['assigned_comparison']=delta
        if complete:
            reference=suites.stock()
            broad=suites.execute('stock_forms',suites.forms)
            for label,report in [('stock',reference),('stock_forms',broad)]:
                ev['rungs']['3'].append(dict(label=label,**report))
                suites.check_suite(ev,label,report)
            expected=suites.statuses('stock_forms')
            expected={k:v for k,v in expected.items() if k[0].startswith(('forma_rows_','forma_set_param::'))}
            from collections import Counter
            ev['capture_comparison']=suites.comparison(Counter(expected),suites.statuses('capture'))
            if not ev['capture_comparison']['named_status_multisets_equal']:
                ev['failed_steps'].append('capture differs from stock forms')
            install.install()
            results=suites.adapted(reference)
            for key,log,baseline,before in [('forma','adapt_forms',broad,'stock_forms'),('adapted','adapted',reference,'stock')]:
                suites.check_suite(ev,key,results[key],suites.compare_logs(before,log),baseline)
                ev['rungs']['3'].append(dict(label=key,**results[key]))
            ev['comparison']={k:v for k,v in results.items() if k not in ['stock','forma','adapted']}
            import diff_progress
            diff_progress.check()
            if '--record' in sys.argv: audit.audit()
            else:
                # Avoid mixing seeded workloads with the stock comparison.
                # This also keeps the mutation runner within two workers.
                with (work/'audit-all.log').open('w') as log:
                    status=subprocess.call([sys.executable,'-Bu',str(here/'audit.py')],stdout=log,stderr=subprocess.STDOUT)
                if status:ev['failed_steps'].append('audit exit '+str(status))
            ev['key_mutations']=lookup.audit_keys()
            ev['sampled_mutations']=audit.report()
            m=ev['sampled_mutations']
            if m['unexplained']:ev['failed_steps'].append('sampled mutations')
        print('baseline failures',ev.get('baseline_failures',[]),'discrepancies',ev['failed_steps'])
        if suites.exit_code(ev):raise SystemExit(suites.exit_code(ev))
try:
    main()
except SystemExit:
    raise
except BaseException as error:
    if not ev['failed_steps']: ev['failed_steps'].append(repr(error))
    raise
finally:
    if 'bench' not in sys.argv:
        path=work/'reuse.json' if '--reuse' in sys.argv else Path('evidence.json')
        path.write_text(json.dumps(ev,indent=2)+'\n')
