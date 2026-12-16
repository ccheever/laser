"""Swap selected bodies in a private workspace. Retain the original test modules."""
from pathlib import Path
import os, re
from workspace import workspace
here=Path(__file__).parent

def body(code, signature, replacement):
    start=code.index('{',code.index(signature)+len(signature))
    indent=code[code.rfind('\n',0,start)+1:start]
    indent=indent[:len(indent)-len(indent.lstrip())]
    end=code.index('\n'+indent+'}',start)
    return code[:start+1]+'\n'+replacement+code[end:]

def overlay(src):
    p=src/'sweep.rs'
    code=p.read_text()
    code=code.replace('    mut apply_edit: impl','    apply_edit: impl').replace('\n    mut probe: impl','\n    probe: impl')
    code+=(here/'overflow.rs').read_text()
    code=body(code,'pub fn capture(', """
        let start=sim.tick().0;
        let mut next=[0];
        let mut samples=Vec::new();
        let mut summary=[0u64;3];
        let limit=(isize::MAX as usize/std::mem::size_of::<(Tick,f32)>()) as u64;
        loop{
            match scenario_k::sc_capture(start,samples.len() as u64,ticks,limit,&mut next).unwrap(){
                0=>break,
                cmd @ (1|4)=>{
                    sim.step(1);
                    let value=probe(&sim.world());
                    if cmd==4 {scenario_overflow();}
                    samples.push((Tick(next[0]),value));
                    assert!(scenario_k::sc_fold(&mut summary,samples.len() as u64,value.to_bits()).unwrap());
                }
                2=>panic!("capacity overflow"),
                3=>unreachable!("sample cursor passed the horizon"),
                _=>unreachable!()
            }
        }
        Self{samples,apex_value:f32::from_bits(summary[0].try_into().unwrap()),ticks_to_apex:summary[1],final_value:f32::from_bits(summary[2].try_into().unwrap())}""")
    fields='trace.apex_value.to_bits(),self.apex_value.to_bits(),trace.ticks_to_apex,self.ticks_to_apex'
    code=body(code,'pub fn error(',f'        f32::from_bits(scenario_k::sc_error({fields}).unwrap())')
    code=body(code,'pub fn satisfied(',f'        scenario_k::sc_satisfied({fields},self.apex_tolerance.to_bits(),self.ticks_tolerance).unwrap()')
    code=body(code,'pub fn sweep_forks<P:',"""
    Ok(ranked(worker(||Ok(base.open()),candidates,0,1,horizon_ticks,budget,target,apply_edit,probe)?))""")
    code=body(code,'pub fn sweep_forks_parallel<G:',"""
    let count:usize=scenario_k::sc_workers(candidates.len() as u64,threads as u64).unwrap().try_into().expect("worker count fits host");
    let workers=std::thread::scope(|s|{
        let handles=(0..count).map(|first|s.spawn(move ||worker(
            ||snapshot.open::<G>().map_err(|e|e.to_string()),candidates,first,count,horizon_ticks,
            budget,target,apply_edit,probe))).collect::<Vec<_>>();
        handles.into_iter().map(|h|h.join().unwrap()).collect::<Vec<_>>()
    });
    let mut indexed=Vec::new();
    for result in workers {indexed.extend(result?);}
    Ok(ranked(indexed))""")
    code=code.replace('#[cfg(test)]',(here/'sweep.rs').read_text()+(here/'sweep_message.rs').read_text()+'#[cfg(test)]',1)
    p.write_text(code)
    p=src/'shrink.rs'
    code=p.read_text()
    code=code[:code.index('/// Replays `schedule`')]+code[code.index('pub fn shrink_schedule('):]
    p.write_text(body(code,'pub fn shrink_schedule(',(here/'shrink.rs').read_text())+(here/'overflow.rs').read_text()+(here/'shrink_message.rs').read_text())
    p=src/'feedback.rs'
    code=p.read_text().replace('responses: BTreeMap<Cause, Vec<(Tick, FeedbackChannel)>>,','tree: Vec<u32>, buckets: Vec<(Cause,Vec<u64>)>,').replace('responses: BTreeMap::new(),','tree:vec![0;4], buckets:Vec::new(),')
    code=code.replace('#[derive(Clone, Debug)]\npub struct FeedbackCoverage','#[derive(Clone)]\npub struct FeedbackCoverage')
    p.write_text(code[:code.index('    pub fn record_event_for')]+(here/'feedback.rs').read_text()+code[code.index('#[cfg(test)]'):])
    p=src/'why.rs'
    code=p.read_text()
    code=code.replace('use exact_game_render_core::{LookReport, Seen};','use exact_game_render_core::LookReport;')
    code=code[:code.index('fn target_matches_owner(')]+Path('oracle/look.rs').read_text()+code[code.index('pub fn why_invisible('):]
    p.write_text(body(code,'pub fn why_invisible(',(here/'why.rs').read_text()))
    p=src/'report.rs'
    code=p.read_text()
    code=code.replace('use std::fmt::{self, Write as _};','use std::fmt;')
    code=body(code,'fn add(&mut self, status:', '''
        let mut a=[self.passed as u64,self.failed as u64,self.refused as u64,self.unverified as u64];
        assert!(scenario_k::sc_count(&mut a,status as u32).unwrap());
        *self=Self::new(a[0] as usize,a[1] as usize,a[2] as usize,a[3] as usize);''')
    code=body(code,'pub fn passed(','''
        scenario_k::sc_passed(self.outcome.refusal().is_none(),self.summary.failed as u64,
                              self.summary.refused as u64).unwrap()''')
    code=body(code,'impl fmt::Display for Report {\n    fn fmt', '''
        let data=frame(self);
        let n=scenario_k::sc_format(&data,&mut []).unwrap();
        if n==u32::MAX {return Err(fmt::Error)}
        let mut bytes=vec![0;n as usize];
        assert_eq!(scenario_k::sc_format(&data,&mut bytes).unwrap(),n);
        f.write_str(std::str::from_utf8(&bytes).unwrap())''')
    code=code[:code.index('fn write_line(')]+code[code.index('pub(crate) fn joined'):]
    code=code[:code.index('impl Status {')]+code[code.index('/// One line and what'):]
    from adapter.report import report
    p.write_text(report(code,body)+'\n'+(here/'frame.rs').read_text())
    p=src/'drive.rs'
    code=p.read_text()
    code=body(code,'pub fn named(name:', '''
        Self::ALL.get(scenario_k::sc_history(name.as_bytes()).unwrap() as usize).copied()''')
    code=body(code,'pub fn name(self)',"""
        let mut bytes=[0;16];
        let n=scenario_k::sc_history_name(self as u32,&mut bytes).unwrap();
        match &bytes[..n as usize] {
            b"uninterrupted"=>"uninterrupted",b"loaded"=>"loaded",b"restarted"=>"restarted",_=>unreachable!()
        }""")
    a=code.index('    if history == History::Restarted')
    code=code[:a]+'''    let mut result=Ok(Vec::new());
    let mut count=0;
    loop {
        let cmd=scenario_k::sc_open_drive(history as u32,count,result.is_ok()).unwrap();
        match cmd {
            0|4=>return result,
            1|2=>result=start().and_then(|sim|continue_drive(sim,&drive,(cmd==2).then_some(load))),
            _=>unreachable!(),
        }
        count+=1;
    }
'''+code[code.index('\n}',a):]
    code=body(code,'pub fn drive_from_save<G:',"""
    let drive=data::decode::<Drive>(bytes).map_err(|e|e.to_string())?;
    let mut result=Ok(Vec::new());
    let mut finished=0;
    loop {
        match scenario_k::sc_open_drive(3,finished,result.is_ok()).unwrap(){
            0|4=>return result,
            3=>result=Sim::load_with::<G>(save,source).map_err(|e|e.to_string()).and_then(|sim|continue_drive(sim,&drive,None)),
            _=>unreachable!(),
        }
        finished+=1;
    }""")
    code=body(code,'fn continue_drive(', (here/'drive.rs').read_text())
    code=code.replace('data::decode(bytes).map_err(|error| error.to_string())?', 'decode_drive(bytes)?')
    code=code.replace('data::decode::<Drive>(bytes).map_err(|e|e.to_string())?', 'decode_drive(bytes)?')
    assert code.count('decode_drive(bytes)?')==2
    p.write_text(code[:code.index('fn enqueue(')]+(here/'drive_message.rs').read_text()+(here/'decode.rs').read_text())

def integrated(s,r,run,ev):
    dest=workspace(s/'adapter',r.parents[1])
    src=dest/'src'
    overlay(src)
    from adapter.runner import run_overlay
    from adapter.boundaries import boundaries
    run_overlay(src,body)
    boundaries(src,body)
    from adapter.presentation import presentation
    presentation(src,body)
    for path in (*dest.glob('tests/**/*'),*dest.glob('examples/**/*')):
        if path.is_file(): assert path.read_bytes()==(r/path.relative_to(dest)).read_bytes()
    for path in src.rglob('*.rs'):
        orig=(r/path.relative_to(dest)).read_text()
        if 'mod tests {' in orig:
            test=orig[orig.index('mod tests {'):]
            assert test in path.read_text()
    from adapter.census import traced,tally
    run('rustc','--edition=2021','--crate-type=rlib','--crate-name=scenario_k',
        traced(s),'-L',s,'-lstatic=sc','-o',s/'libscenario_k.rlib',cwd=dest)
    flags='\x1f'.join([f'-Ldependency={s}','--extern',f'scenario_k={s}/libscenario_k.rlib'])
    env=dict(os.environ,CARGO_TARGET_DIR=str(s/'integrated-target'),CARGO_ENCODED_RUSTFLAGS=flags,
             CARGO_ENCODED_RUSTDOCFLAGS=flags,CARGO_PROFILE_DEV_DEBUG='0')
    counts={}
    census={}
    bindings={}
    for name in ['scenario','playtest']:
        result=run('cargo','test','--offline','--locked','-p','exact-game-'+name,'--','--show-output',cwd=dest,env=env)
        (s/(name+'.log')).write_text(result)
        counts[name]=sum(map(int,re.findall(r'test result: ok. (\d+) passed',result)))
        census[name]=tally(result)
        bindings[name]=sorted(set(re.findall(r'^SC_CALL (sc_\w+)$',result,re.M)))
        assert counts[name]>0
    assert counts=={'scenario':ev['stock_tests'],'playtest':ev['stock_playtest']},counts
    for src in r.glob('tests/*.rs'):
        seen=census['scenario']['tests/'+src.name]
        assert seen and all(seen.values()),seen
    assert census['playtest']['tests/playtest.rs']['input_click_owner_and_drive_parity']
    ev['integration']=dict(passed=counts,first_k_return=census,returned_bindings=bindings,scope='Selected bodies only. Not whole-crate rung 3.')
    print(counts,flush=True)
    from adapter.bypass import check
    check(s,dest,env,ev,bindings)
    from adapter.feedback import compare_feedback
    compare_feedback(s,dest,run,env,ev)
    from adapter.cli import cli
    cli(s,dest,run,env,ev)
    from adapter.bypass import inventory
    inventory(dest,ev)
    from adapter.wasm import wasm_example
    wasm_example(s,r,dest,run,ev)
