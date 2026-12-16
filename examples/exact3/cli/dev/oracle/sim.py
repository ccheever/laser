import shutil


def stage(root,w,oracle):
    src=(root/'cli/src/ops/dev.rs').read_text()
    old=src[src.index('fn stamped_bundle_id('):src.index('fn prune_stale_ios_runs(')]
    ad=(oracle/'adapter/command.rs').read_text()
    new=ad[:ad.index('fn dev_refusal(')]+(oracle/'adapter/simulator.rs').read_text()
    (w/'old_sim.rs').write_text(old)
    (w/'new_sim.rs').write_text(new)
    shutil.copy(oracle/'sim_cases.rs',w)
    shutil.copy(oracle/"sim_entry.rs",w)


def compare(run,w,oracle):
    stage(run.tree,w,oracle)
    run.link(w/'sim_cases.rs','sim_cases','-L','.','-lstatic=manual',crates=['exact_apple_tool','tempfile'])
    assert int(run.run(w/'sim_cases'))==877
    return dict(bundles=12,ambiguities=5,selections=360,sorts=20,prompts=480)


def replay(oracle):
    from replay import lit
    import json
    tests=r'''
fn xdi_bundle_test(src,want: Slice[u8],has: bool) -> bool:
    facets fuel
    var tape: FixedArray[u32,256]=fixed_new()
    var canon: FixedArray[u8,256]=fixed_new()
    var d: FixedArray[u8,256]=fixed_new()
    let n=xcli_bundle(src:,edit tape: tape.as_mut_slice(),edit canon: canon.as_mut_slice(),edit d: d.as_mut_slice())
    if not has: return n==-2
    return n==as_i64(want.len) and d.as_slice().eq_at(0,want)

fn xdi_pick_test(s: Slice[u8],ok: bool,count: u32,want: i64) -> bool:
    facets fuel
    var detail: FixedArray[u64,3]=fixed_new()
    return xcli_sim_pick(ok:,count:,line: s,edit detail: detail.as_mut_slice())==want

fn xdi_sim_test(force,explicit,term: bool,env,plan: Slice[u8],mode,choice,answer: u32) -> bool:
    facets fuel
    var st: FixedArray[u32,2]=fixed_new()
    var op: u32=0
    for i in 0..<plan.len:
        var status: u32=0
        if op==5: status=choice
        if op==6: status=answer
        if op==2 and answer==3: status=2
        op=xcli_sim(op:,status:,pick: force,explicit:,terminal: term,env:,edit st: st.as_mut_slice())
        if op!=as_u32(plan[i]): return false
    return mode==st[1]
'''.replace('    ','\t')
    def add(name,expr):
        nonlocal tests
        tests+=f'pub fn test_xcli_sim_{name}() -> bool:\n\treturn {expr}\n'
    for i,(s,want) in enumerate([('{}',None),('[]',None),('null',None),('{"id":"abc"}','abc'),
            ('{"app":{"id":"β"},"id":"foo"}','β'),('{"id":"ok","app":{"id":null}}',None),
            ('{"id":"ok","app":[]}',"ok"),('{"app":{"sub":1},"id":"ok"}','ok'),
            ('{"app":{"id":"\\u0061"},"app":{"id":"b"}}','b'),('{"id":7}',None),
            ('{"id":""}',''),('{',None),('{"app":{"id":"\\ud83d\\ude80"}}','🚀')]):
        add(f'bundle{i}',f'xdi_bundle_test(src: {lit(s)},want: {lit(want or "")},has: {str(want is not None).lower()})')
    for i,(s,want) in enumerate([('',1),('error',0),('\n',1),('q',0),('Q',0),(' q \n',0),('💚',-50),('0',-51),('1',1),('-1',-50),('+2',2),('02',2),('3',3),('4',4),('5',-51),('1.0',-50),('  2\u00a0\n',2),('18446744073709551615',-51),('18446744073709551616',-50),('-0',-50),('+',-50),('0x2',-50),('00',-51),('٣',-50),('99999999999999999999',-50),('2',-43)]):
        add(f'pick{i}',f'xdi_pick_test(s: {lit(s)},ok: {str(i!=1).lower()},count: {0 if i==25 else 4},want: {want})')
    for i,(force,explicit,term,env,choice,answer,mode,plan) in enumerate([
            (0,0,0,'',0,0,0,[1,2,3,4,5,8]),(0,0,0,' P ',0,0,2,[1,2,3,4,5,7,8]),
            (0,1,0,'',0,0,1,[2,3,4,5,7,8]),(0,1,0,'',1,0,1,[2,3,4,5,11]),
            (0,0,1,'\u00a0',1,0,0,[1,2,3,4,5,6,7,8]),(0,0,0,'',2,0,0,[1,2,3,4,5,10]),
            (1,1,1,'',0,1,0,[2,3,4,5,6,9]),(1,0,0,'',0,2,0,[2,3,4,5,6,10]),
            (1,0,1,'',0,0,0,[2,3,4,5,6,7,8]),(0,1,0,'',0,3,1,[2,10])]):
        f,e,t=map(lambda x:str(bool(x)).lower(),[force,explicit,term])
        add(f'select{i}',f'xdi_sim_test(force: {f},explicit: {e},term: {t},env: {lit(env)},plan: {lit(bytes(plan))},mode: {mode},choice: {choice},answer: {answer})')
    add('probe','not xcli_sim_probe(count: 1) and xcli_sim_probe(count: 2)')
    add('tags',' and '.join(f'xcli_sim_tags(booted: {str(i%2!=0).lower()},known: {str(i>=2).lower()},id: b"x",last: b"x")=={n}' for i,n in enumerate([0,46,47,48])))
    return tests


def mutations(run,batch,body,tests):
    seeds=[
        ('nested','(nested or not found)','(nested or found)','bundle3'),
        ('mask','found=nested','found=false','bundle5'),
        ('map','member==2 and not nested','member==2 and nested','bundle4'),
        ('unicode','if n==2 and key','if n==3 and key','bundle12'),
        ('booted','return count>=2','return count>2','probe'),
        ('last','if known and xdw_eq','if not known and xdw_eq','tags'),
        ('cancel','s[0]==81','s[0]==82','pick4'),
        ('default','if s.len==0: return 1','if s.len==0: return 0','pick0'),
        ('empty','if count==0: return -43','if count==0: return 0','pick25'),
        ('read','if not ok: return 0','if not ok: return 1','pick1'),
        ('plus','if s[0]==43','if s[0]==45','pick10'),
        ('bounds','value>as_u64(count)','value>=as_u64(count)','pick13'),
        ('overflow','and v>5','and v>=5','pick17'),
        ('memory','else if st[1]!=0: next=7','else if st[1]==0: next=7','select2'),
        ('blank','if bounds.hi!=bounds.lo','if bounds.hi==bounds.lo','select4'),
        ('ambiguous','if terminal: next=6','if not terminal: next=6','select3'),
        ('prompt','if pick: next=6','if not pick: next=6','select6')]
    return batch.refuse(run,body,tests,['simulator'],[(a,b,c,'sim_'+d) for a,b,c,d in seeds],5,'dev')
