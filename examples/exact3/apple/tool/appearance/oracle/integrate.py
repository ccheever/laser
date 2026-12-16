"""Stock controls and the lead's selection adapter in the disposable tree."""
from pathlib import Path
import collections, json, os, platform, re, shutil, subprocess, sys
from check import work, tree, rust, root, run, build

tool=tree/'apple/tool'
lead=root.parent
joined=work/'joined'
changes=['src/lib.rs','src/selection.rs','src/selection/canvas.rs','src/selection/fields.rs']
def restore():
    for name in changes:
        if (rust/'apple/tool'/name).exists():
            shutil.copyfile(rust/'apple/tool'/name,tool/name)
    for name in ['build.rs','src/at_bridge.rs','src/selection/at_views.rs','src/selection/at_test_inputs.rs']:
        if (rust/'apple/tool'/name).exists(): raise ValueError(name)
        (tool/name).unlink(missing_ok=True)

def install():
    os.chdir(lead/'selection')
    sys.path.insert(0,str(lead/'selection/oracle'))
    import replay
    joined.mkdir(exist_ok=True)
    shutil.copyfile(lead/'types.lsrk',joined/'types.lsrk')
    (joined/'apple_tool.lsrk').write_text(replay.source())
    stats=build('joined/apple_tool.lsrk',['--static-lib','joined/libat.a','--emit-abi','joined/abi'])
    os.chdir(lead)
    sys.path.insert(0,str(lead/'oracle'))
    from linked import install_selection
    shutil.copyfile('vendor/engine/core_plan/bytecode/oracle/adapter/tables.rs',tool/'examples/at_core_tables.in')
    install_selection(tool)
    shutil.copyfile('oracle/adapter/build.rs',tool/'build.rs')
    with (tool/'src/lib.rs').open('a') as lib:
        lib.write('\nmod at_bridge;\n')
    bindings=(joined/'abi/apple_tool.rs').read_text()
    # Observe successful calls in a scratch copy of the generated bindings.
    def probe(m):
        return m[0]+' if st == 0 { eprintln!("K_CALL '+m[1]+'"); }'
    observed,n=re.subn(r'let st = unsafe \{ laser_(at_selection_\w+)\(.*?;',probe,bindings)
    assert n
    (tool/'src/at_bridge.rs').write_text(observed)
    os.chdir(root)
    return stats

def suite(label,package,targets,flags,extra=None):
    args=['cargo','test','--offline','--locked','-p',package,*targets,'--','--test-threads=1','--nocapture',*flags]
    env=dict(os.environ,AT_WORK=str(joined),CLANG_MODULE_CACHE_PATH=str(work/'clang-cache'),
             SWIFT_MODULECACHE_PATH=str(work/'swift-cache'))
    env['TMPDIR']=str(work.parent)
    env.update(extra or {})
    command=' '.join(args)
    if label.endswith('-text_product'):
        # Apple's Python launcher may inject the macOS SDK into the iOS input key.
        env.pop('SDKROOT',None)
    p=subprocess.run(args,env=env,cwd=tree,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (work/(label+'.log')).write_text(p.stdout)
    counts=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;',p.stdout)
    if '--lib' in targets or '--test' in targets: counts=counts[-1:]
    failures=re.findall(r'^    (\S+)\s*$',p.stdout.split('failures:\n')[-1],re.M) if p.returncode else []
    result=dict(command=command,exit=p.returncode,failures=failures,
                calls=collections.Counter(re.findall(r'K_CALL (at_selection_\w+)',p.stdout)))
    for key,numbers in zip(['passed','failed','ignored'],zip(*counts)):
        result[key]=sum(map(int,numbers))
    if p.returncode:
        lines=p.stdout.splitlines()
        result['output']=[line.replace(str(work),'$WORK') for line in lines
                          if 'ratchets_tests.rs:119' in line or 'Swift has ' in line
                          or 'qualified styles build their native product' in line or 'test result: FAILED' in line]
        if not result['output']: result['output']=p.stdout[-2000:].replace(str(work),'$WORK')
    print(label,counts,failures,flush=True)
    if not counts: raise RuntimeError(p.stdout[-2000:])
    return result

def catalogue():
    cmd='cargo run --offline --locked -p exact-apple-tool --bin exact-apple-tool -- prebuild simulator'
    env=dict(os.environ,EXACT_APPLE_CATALOGUE_CACHE=str(work/'catalogue-cache'))
    env['TMPDIR']=str(work.parent)
    env.pop('SDKROOT',None)
    p=subprocess.run(cmd.split(),cwd=tree,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (work/'prebuild.log').write_text(p.stdout)
    return catalogue_result(cmd,p.returncode,p.stdout)

def catalogue_result(cmd,code,log):
    result=dict(command=cmd,exit=code)
    if code:
        result['output']=log[-1800:].replace(str(work),'$WORK')
    else:
        matched=re.search(r'Apple simulator catalogue restored (\d+)/(\d+) archives',log)
        if matched: result.update(restored=int(matched[1]),archives=int(matched[2]))
    return result

def integrated():
    jobs=[('appearance','exact-apple-tool',['--test','appearance'],[]),
          ('text','exact-apple-tool',['--test','text_styles'],['text_style_','text_styles_presented','selectable_prose_','product_text_']),
          ('tool','exact-apple-tool',['--lib'],['--skip','terminating_an_exited_process_is_done_and_a_refused_signal_is_not']),
          ('macos','exact-macos',['--tests'],[])]
    if platform.system()=='Darwin':
        jobs += [('text_product','exact-apple-tool',['--test','text_styles'],
                  ['--ignored','--exact','product_text_build_presents_each_qualified_style']),
                 ('video','exact-apple-tool',['--test','video_object_fit'],[]),
                 ('box','exact-apple-tool',['--test','box_shadow'],[])]
    else:
        jobs=[j for j in jobs if j[0]!='macos']
    restore()
    summary={}
    if platform.system()=='Darwin':
        summary['prebuild']=catalogue()
    else:
        summary['not_run']=['Swift video execution','CoreText probes','corner radius probes',
                            'HitProbe','box_shadow','text_product','simulator catalogue','exact-macos']
    try:
        for mode in ['stock','linked']:
            if mode=='linked': summary['build']=install()
            summary[mode]={}
            for key,*args in jobs:
                result=suite(mode+'-'+key,*args)
                summary[mode][key]=result
                (work/'integration.json').write_text(json.dumps(summary,indent=2)+'\n')
        summary.update(extended())
    finally:
        os.chdir(root)
        restore()
    validate(summary)
    return summary

def validate(summary):
    from adapter_controls import observed
    assert summary['stock'].keys()==summary['linked'].keys()
    for key in summary['stock']:
        a,b=summary['stock'][key],summary['linked'][key]
        assert not a['calls']
        if key!='video': assert b['calls'],key
        if any(a[k]!=b[k] for k in ['exit','passed','failed','ignored','failures']): raise RuntimeError(key)
        if a['exit']:
            if not a['failures'] or len(a['failures'])!=a['failed']: raise RuntimeError(a)
            print('Matching stock failures',key,a['failures'],flush=True)
    for key, required in [('appearance',['appearance_effects','appearance','style_rows']),
                          ('text',['native_hints','style_rows'])]:
        for name in required:
            assert observed(summary['linked'][key],name)
    if 'text_product' in summary['linked']:
        assert observed(summary['linked']['text_product'],'style_rows')
    if 'box' in summary['linked']:
        assert summary['linked']['box']['calls']['at_selection_uses_box_transforms']>=4

def combined_graph():
    # Use the lead's current writer order and projections without touching its outputs.
    program = '''
import combined,inventory,json
groups=[r["group"] for r in combined.manifest() if list(combined.sources(r["group"]))]
assert "appearance" in groups
source,paths=combined.graph(groups)
(combined.WORK/"joined/combined.lsrk").write_text(source)
print(json.dumps(dict(groups=groups,files=len(paths),inventory=inventory.audit())))
'''
    joined.mkdir(exist_ok=True)
    shutil.copyfile(lead/'types.lsrk',joined/'types.lsrk')
    text,_=run([sys.executable,'-B','-c',program],lead,dict(os.environ,PYTHONPATH='oracle'))
    graph=json.loads(text)
    graph.update(build('joined/combined.lsrk',['--static-lib','joined/libcombined.a']))
    return graph

def extended():
    from adapter_controls import controls
    args='cargo run --offline --locked -p exact-apple-tool --example appearance_oracle'
    data,trace=run(args.split(),tree,dict(os.environ,AT_WORK=str(joined)))
    stock=Path('oracle/vectors.jsonl').read_text().splitlines()
    assert data.splitlines()==[s for s in stock if json.loads(s)[0] not in ('video','corner','clamp','radius','raster','blur')]
    calls=collections.Counter(re.findall(r'K_CALL (at_selection_\w+)',trace))
    for k in ['appearance','appearance_effects','style_rows']:
        assert calls['at_selection_'+k]==sum(json.loads(line)[0]=='plan' for line in stock)
    negative=controls(suite)
    return dict(oracle=dict(command=args,rows=len(data.splitlines()),calls=calls),bypass=negative,
                controls=dict(entries=len(negative),skipped_calls_refused=sum(r['refused_by_trace'] for r in negative.values()),
                              corrupted_answers_refused=sum(bool(r['corrupted_result_refused']) for r in negative.values())))
