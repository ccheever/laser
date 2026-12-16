from pathlib import Path
import os
import integration as it

def native_scene(run,work,tree,expected):
    site=it.stage(tree,work/'native_observer')
    with (site/'src/scene_bridge.rs').open('a') as f:
        f.write('\n'+Path('oracle/runtime.rs').read_text())
    _,flags,libs=it.artifacts(run,tree,True)
    os.environ['CARGO_MANIFEST_DIR']=str(tree/'apple/images')
    os.environ['OUT_DIR']=str(work/'stock_out')
    run(*flags,'--test','--cfg','feature="reports"',*it.extern(libs,it.deps+' '+it.devdeps),
        site/'src/lib.rs','-o',work/'observe_native')
    log=run(work/'observe_native','aim_oracle','--nocapture','--test-threads=1',cwd=tree/'apple/images')
    os.environ.pop('RUSTFLAGS',None)
    rows=[line.split('AIM ',1)[1] for line in log.splitlines() if 'AIM ' in line]
    want=[line for line in expected.splitlines() if line.split()[0] in ('map','project','target','flight','take','ack','style')]
    assert rows and rows==want,(set(rows)-set(want),set(want)-set(rows))
    return len(rows)

def harvest(run,work,tree):
    (work/'stock_tree').mkdir()
    site=it.stage(tree,work/'stock_tree')
    for path,extra in [('scene_bridge.rs','runtime.rs'),('lib.rs','session.rs')]:
        if Path('oracle',extra).exists():
            with (site/'src'/path).open('a') as f:
                f.write('\n'+Path('oracle',extra).read_text())
    cmd,flags,libs=it.artifacts(run,tree,False)
    os.environ['CARGO_MANIFEST_DIR']=str(tree/'apple/images')
    os.environ['OUT_DIR']=str(work/'stock_out')
    run(*flags,'--test',*it.extern(libs,it.deps+' '+it.devdeps),site/'src/lib.rs','-o',work/'observer')
    observed=run(work/'observer','aim_oracle','--nocapture','--test-threads=1',cwd=tree/'apple/images')
    lines=[line.split('AIM ',1)[1] for line in observed.splitlines() if 'AIM ' in line]
    assert lines
    return '\n'.join(lines)+'\n'

def cases():
    groups={}
    for row in Path('oracle/runtime.tsv').read_text().splitlines():
        tag,*args=row.split()
        groups.setdefault(tag,[]).append(args)
    tests=[]
    for tag in ['map','project','target']:
        lines=[f'pub fn test_aim_{tag}() -> bool:']
        for args in groups[tag]:
            if tag=='map':
                i,k,r=args
                lines+= [f'if aim_map(code: {i},role: false)!={k} or aim_map(code: {i},role: true)!={r}: return false']
            if tag=='project':
                i,image,lazy,access,k,bits,r,state,value=args
                lines+=[f'if aim_map(code: {i},role: true)!={r}: return false',
                        f'if aim_project(kind: {i},flags: 3,image: {image},lazy: {lazy})!={(int(bits)<<32)+int(k)}: return false',
                        f'if aim_accessible(accessible: {access},state: 7,value: 8)!={(int(value)<<32)+int(state)}: return false']
            if tag=='target':
                rev,h,inert,g,actual,flags,result=args
                lines+=[f'if aim_scroll_target(rev: {rev},shown: {h},old: false,inert: {inert},found: true,gen: {g},actual: {actual},flags: {flags})!={result}: return false']
        tests.append('\n\t'.join(lines+['return true'])+'\n')
    id,rev,gen,inner,ir,ig,blocked=groups['take'][0]
    step=f'outer: {rev},have: true,session: {inner},rev: {ir},gen: {ig},delta: true,paired: false,whole: true,removals: false,parents: false'
    lines=['pub fn test_aim_lifecycle() -> bool:','var s: FixedArray[u64,10]=fixed_new()',
           f'if not aim_scene(edit s: s.as_mut_slice(),session: {id}): return false',
           f'if aim_take_step(edit s: s.as_mut_slice(),phase: 3,{step})!=5: return false',
           f'if (aim_take_step(edit s: s.as_mut_slice(),phase: 0,{step})==0)!={blocked}: return false']
    for ready in ['true','false']:
        for active,sid,r,g,status,mapping in groups['flight']:
            if active!=ready: continue
            code=32 if status=='0' else int(status)
            lines+=[f'if aim_flight_step(edit s: s.as_mut_slice(),phase: 0,outer: {rev},generation: {gen},session: {sid},rev: {r},gen: {g},refuse: false,dialogs: false,result: 0)!={code}: return false',
                    f'if aim_inner(s: s.as_slice(),outer: {rev},target: {r})!={mapping}: return false']
        if ready=='true':
            for phase,code in [(1,33),(2,groups['ack'][0][0])]:
                lines.append(f'if aim_flight_step(edit s: s.as_mut_slice(),phase: {phase},outer: {rev},generation: {gen},session: {id},rev: {rev},gen: {gen},refuse: false,dialogs: false,result: 0)!={code}: return false')
    tests.append('\n\t'.join(lines+['return true'])+'\n')
    messages=['pub fn test_aim_diagnostics() -> bool:', 'var b: FixedArray[u8,160]=fixed_new()']
    for kind,v,*words in groups['message']:
        msg=' '.join(words)
        messages.append(f'if aim_message(edit dst: b.as_mut_slice(),kind: {kind},verdict: {v})!={len(msg)} or not b.as_slice().eq_at(0,b"{msg}"): return false')
    tests.append('\n\t'.join(messages+['return true'])+'\n')
    return tests+[session_cases(groups),style_cases(groups['style'])]

def session_cases(groups):
    lines=['pub fn test_aim_reports() -> bool:', 'var q: Arena[u32]=arena_new(0)','var head: u32=0','var count: u32=0']
    for policy,opened,ok in groups['create']:
        lines.append(f'if (aim_create(policy: {policy},open: {opened},loaded: false)==2)!={ok}: return false')
    for sid,off,mx,ok in groups['scroll']:
        lines.append(f'if (aim_scroll_step(session: {sid},current: 28,offset: f64_from_bits({off}),maximum: f64_from_bits({mx}),seed: 0)==3)!={ok}: return false')
    for start,n,ok in groups['size']:
        lines.append(f'if aim_size_source(data: b"a\\xc3\\xa9",offset: {start},count: {n})!={ok}: return false')
    for i,ok,queued,held in groups['queue']:
        lines.append(f'if aim_post(same: true,skip: false,resolved: true,live: true)!={ok}: return false')
        lines.append(f'if (aim_enqueue(edit slots: q,edit head:,edit count:)=={i})!={queued} or count!={held}: return false')
    for sid,node,gen,kind,phase,ok in groups['edit']:
        lines.append(f'if aim_edit_queued(tag: 4,target: 7,wanted: 4,node: {node},generation: {gen},engine: true,known: true,session: {sid},current: 28,kind: {kind},phase: {phase})!={ok}: return false')
    return '\n\t'.join(lines+['return true'])+'\n'

def style_cases(records):
    lines=['pub fn test_aim_image_styles() -> bool:',
           'var palette: FixedArray[u32,12]=fixed_new()',
           'var tint: FixedArray[u32,2]=fixed_new()',
           'var row: FixedArray[u32,18]=fixed_new()',
           'tint[0]=71','tint[1]=72']
    for i,v in enumerate([11,12,13,21,22,23,31,32,33,41,42,43]):
        lines.append(f'palette[{i}]={v}')
    for kind,n,tinted,status,*words in records:
        assert len(words)==18
        lines.append(f'if scene_for_image(node: 42,fit: 0,extend: 0,tint: tint.as_slice().take({2 if tinted=="true" else 0}),symbol_ink: aim_tint(kind: {kind},tint: 1),rendering: 0,palette: palette.as_slice().take({3*int(n)}),edit row: row.as_mut_slice())!={status}: return false')
        if status=='1':
            for i,v in enumerate(words):
                lines.append(f'if row[{i}]!={v}: return false')
    return '\n\t'.join(lines+['return true'])+'\n'

def queue_cases():
    trace=[line.split()[1:] for line in Path('oracle/runtime.tsv').read_text().splitlines() if line.startswith('queue ')]
    assert trace
    lines=['pub fn test_aim_queue_trace() -> bool:', 'var q: Arena[u32]=arena_new(0)','var head: u32=0','var count: u32=0']
    for i,_,queued,held in trace:
        lines.append(f'if (aim_enqueue(edit slots: q,edit head:,edit count:)=={i})!={queued} or count!={held}: return false')
    return '\n\t'.join(lines+['return true'])+'\n'

def floats(run,work,tree,n):
    from adapter.install import install
    import shutil
    run('rustc','--edition=2021','-O','-Awarnings','oracle/scroll_floats.rs','-L',work,
        '-lstatic=images','-o',work/'scroll_floats')
    rows,steps=map(int,run(work/'scroll_floats').split())
    assert rows and steps
    _,flags,libs=it.artifacts(run,tree,False)
    os.environ['CARGO_MANIFEST_DIR']=str(tree/'apple/images')
    os.environ['AIM_ROWS']=str(n)
    for arm in ['stock','adapter']:
        folder=work/('float_'+arm)
        site=it.stage(tree,folder)
        link=[]
        if arm=='adapter':
            shutil.copytree(work/'adapter_out',folder/'adapter_out')
            install(site)
            link=['-L',work,'-lstatic=images','-lstatic=store']
        os.environ['OUT_DIR']=str((folder if arm=='adapter' else work)/(arm+'_out'))
        os.environ['AIM_BITS']=str(folder/'bits')
        with (site/'src/scene_bridge.rs').open('a') as f:
            f.write('\n'+Path('oracle/float.rs').read_text())
        run(*flags,'--test',*link,*it.extern(libs,it.deps+' '+it.devdeps),site/'src/lib.rs','-o',folder/'float')
        log=run(folder/'float','--exact','scene_bridge::aim_project_floats',cwd=tree/'apple/images')
        assert '1 passed' in log,log
    stock=(work/'float_stock/bits').read_bytes().splitlines()
    mixed=(work/'float_adapter/bits').read_bytes().splitlines()
    assert len(stock)==len(mixed)==n
    for i,(a,b) in enumerate(zip(stock,mixed)):
        assert a==b,(i,a,b)
    return dict(projections=len(stock),refused=sum(b'invalid type' in a for a in stock),scroll_rows=rows,scroll_steps=steps)
