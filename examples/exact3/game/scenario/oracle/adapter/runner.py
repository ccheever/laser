from pathlib import Path
here=Path(__file__).parent

def run_overlay(src,body):
    p=src/'run.rs'
    code=p.read_text()
    a=code.index('        let start = scenario',code.index('    fn open<G:'))
    code=code[:a]+(here/'origin.rs').read_text()+code[code.index('        sim.hold_confirmation();',a):]
    code=code.replace('let mut stopped = None;', 'let mut stopped = 0u32;')
    code=code.replace('if let Some(at) = stopped {','if stopped!=0 { let at=stopped;')
    start=code.index('            if matches!(status, Status::Failed')
    end=code.index('            report.push(',start)
    code=code[:start]+'''            stopped=scenario_k::sc_stop(stopped,position.try_into().unwrap(),status as u32).unwrap();
'''+code[end:]
    start=code.index('            let size_valid =')
    end=code.index('                out.push(format!',start)
    code=code[:start]+'''            let facts=spec.size.into_iter().chain([spec.scale]).chain(spec.safe_area).map(f32::to_bits).collect::<Vec<_>>();
            let reason=scenario_k::sc_dimensions(&facts,pixels[0],pixels[1]).unwrap();
            if reason==1 {
'''+code[end:]
    code=code.replace('else if pixels[0] == 0 || pixels[1] == 0','else if reason==2')
    code=code.replace('if spec.is_none() {','''let [w,h]=spec.map_or([0.0;2],|s|s.size);
                    let reason=scenario_k::sc_point(spec.is_some(),point[0].to_bits(),point[1].to_bits(),w.to_bits(),h.to_bits()).unwrap();
                    if reason==1 {''')
    code=code.replace('!point.iter().all(|value| value.is_finite())','reason==2')
    start=code.index('else if spec.is_some_and(')
    code=code[:start]+'else if reason==3 {'+code[code.index('}) {',start)+4:]
    start=code.index('        let result = match step {')
    end=code.index('        let collected =',start)
    code=code[:start]+'''        if let Step::Wait{condition,at_most}=step {return self.wait(condition,*at_most);}
'''+(here/'dispatch.rs').read_text()+code[end:]
    code=code.replace('self.input(player, InputKind::Pointer(spec.pointer(phase, point)))?;\n        self.ticks(1, true).map(|_| ())','self.input(player, InputKind::Pointer(spec.pointer(phase, point)))')
    code=code.replace('if value.holds {','let verdict=scenario_k::sc_wait(value.holds,elapsed,at_most).unwrap();\n            if verdict==0 {')
    code=code.replace('if elapsed == at_most {','if verdict==1 {')
    code=code.replace('if advanced == 0 {','let refusal=scenario_k::sc_advance(tick_before.0,tick_after.0,self.sim.is_paused()).unwrap();\n        if refusal!=0 {')
    code=code.replace('return Err(if self.sim.is_paused() {','return Err(if refusal==1 {')
    p.write_text(code+'\n'+(here/'steps.rs').read_text())

    p=src/'run/types.rs'
    code=p.read_text()
    code=body(code,'impl fmt::Display for JournalRange {\n    fn fmt', '''
        let mut bytes=[0;40];
        let (last,ticks)=match self{ Self::SinceLastStep=>(true,0),Self::SinceTicks(t)=>(false,*t) };
        let n=scenario_k::sc_range(last,ticks,&mut bytes).unwrap();
        f.write_str(std::str::from_utf8(&bytes[..n as usize]).unwrap())''')
    code=body(code,'impl fmt::Display for BudgetKind {\n    fn fmt', '''
        let mut bytes=[0;24];
        let n=scenario_k::sc_budget_name(*self as u32,&mut bytes).unwrap();
        f.write_str(std::str::from_utf8(&bytes[..n as usize]).unwrap())''')
    p.write_text(code)

    p=src/'run/observe.rs'
    code=p.read_text()
    start=code.index('            JournalRange::SinceTicks(ticks) =>')
    code=code[:start]+'''            JournalRange::SinceTicks(ticks) => scenario_k::sc_entries(
                &self.journal.iter().map(|e|e.tick().0).collect::<Vec<_>>(), current, ticks).unwrap() as usize,
'''+code[code.index('        };',start):]
    code=code.replace('all.len().saturating_sub(8)','scenario_k::sc_omitted(all.len().try_into().unwrap()).unwrap() as usize')
    start=code.index('        let mut records =')
    code=code[:start]+(here/'look.rs').read_text()+code[code.index('        let minimum =',start):]
    code=code.replace('inside(view),','values[10]!=0,').replace('inside(safe)','values[11]!=0')
    start=code.index('        let worst =')
    end=code.index('            return (',start)
    code=code[:start]+'''        let values=self.samples.iter().map(|s|s.value(budget.kind)).collect::<Vec<_>>();
        let mut index=[0];
        let result=scenario_k::sc_budget(&values,budget.at_most,exact_game_core::Counters::COUNTED,
                                         budget.kind==BudgetKind::BytesUploaded,&mut index).unwrap();
        if result==2 {
'''+code[end:]
    code=code.replace('if budget.kind != BudgetKind::BytesUploaded && !exact_game_core::Counters::COUNTED {','if result==3 {')
    code=code.replace('let value = worst.value(budget.kind);','let worst=self.samples[index[0] as usize];\n        let value = worst.value(budget.kind);')
    code=code.replace('if value <= budget.at_most {','if result==0 {')
    start=code.index('        let moved_world =')
    end=code.index('        if !moved_world',start)
    code=code[:start]+'''        let flags=pin.world.is_some() as u32+2*pin.emitted.is_some() as u32;
        let moved=scenario_k::sc_pin(flags,world,emitted,pin.world.unwrap_or(0),pin.emitted.unwrap_or(0)).unwrap();
        let moved_world=moved&1!=0;
        let moved_emitted=moved&2!=0;
'''+code[end:]
    p.write_text(code)

    p=src/'run/rollback.rs'
    code=p.read_text()
    start=code.index('        if inputs.iter().any')
    code=code[:start]+'''        let offsets=inputs.iter().map(|i|i.after).collect::<Vec<_>>();
        if !scenario_k::sc_rollback(ticks,&offsets).unwrap() {
            return Err(sc_rollback_message(17,0,"",""));
        }
'''+code[code.index('        let checkpoint =',start):]
    start=code.index('    let capacity = usize::try_from')
    code=code[:start]+'''    match scenario_k::sc_reserve(ticks,usize::MAX as u64,isize::MAX as u64,std::mem::size_of::<T>() as u64).unwrap() {
        1=>return Err(sc_rollback_message(1,0,"","")),
        2=>return Err(sc_rollback_message(2,0,"","")),
        _=>{}
    }
    let capacity=ticks as usize;
'''+code[code.index('    let mut rows',start):]
    code=code[:code.index('        let events_at =')]+code[code.index('        #[cfg(debug_assertions)]\n        let mut expected'):]
    code=code[:code.index('        let mut left =')]+(here/'resim.rs').read_text()+code[code.index('\n    }\n}\n\nfn reserved'):]
    code=code[:code.index("    rows.try_reserve_exact")]+'''    rows.try_reserve_exact(capacity).map_err(|_|sc_rollback_message(2,0,"",""))?;
    Ok(rows)
}
'''
    p.write_text(code+(here/'rollback_message.rs').read_text())
    p=src/'run/replay.rs'
    p.write_text(body(p.read_text(),'pub(super) fn record_replay',(here/'recording.rs').read_text())+(here/'replay_message.rs').read_text())
