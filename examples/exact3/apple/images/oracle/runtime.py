from pathlib import Path
import os
import integration as it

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
                lines+=[f'if aim_project(kind: {i},flags: 3,image: {image},lazy: {lazy})!={(int(bits)<<32)+int(k)}: return false',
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
    return tests
