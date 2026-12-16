from pathlib import Path
here=Path(__file__).parent

def run_overlay(src,body):
    p=src/'run.rs'
    code=p.read_text()
    a=code.index('#[derive(Clone, Copy, Debug)]\nstruct Sample {')
    code=code[:a]+code[code.index('struct Runner {',a):]
    code=code.replace('samples: Vec<Sample>', 'pending_pins: Vec<scenario_k::ScPinFacts>,\n    samples: Vec<Sample>')
    code=code.replace('samples: Vec::new(),','pending_pins: Vec::new(),\n            samples: Vec::new(),')
    code=code.replace('samples: Vec<Sample>' , 'samples: Vec<scenario_k::ScTickSample>')
    code=code.replace('specs: Vec<ViewStart>', 'specs: Vec<Screen>')
    code=code.replace('specs: start.views.clone()', 'specs')
    code=body(code,'fn open_refused(',"""
        let mut report=Report::refused(&self.name,&why);
        report.refusal_details.push(why.clone());
        let mut lines=PendingLines::default();
        for i in 0..self.lines.state[0] {
            lines.append(self.lines.get(i).text(),Status::Refused,why.clone());
        }
        lines.publish(&mut report);
        report""")
    code+=(here/'rows.rs').read_text()
    a=code.index('        let start = scenario',code.index('    fn open<G:'))
    code=code[:a]+(here/'origin.rs').read_text()+code[code.index('        sim.hold_confirmation();',a):]
    start=code.index('        let result = match step {')
    end=code.index('        let collected =',start)
    code=code[:start]+'''        if let Step::Wait{condition,at_most}=step {return self.wait(condition,*at_most);}
'''+(here/'dispatch.rs').read_text()+code[end:]
    code=code.replace('self.input(player, InputKind::Pointer(spec.pointer(phase, point)))?;\n        self.ticks(1, true).map(|_| ())','self.input(player, InputKind::Pointer(spec.pointer(phase, point)))')
    code=code.replace('if value.holds {','let verdict=scenario_k::sc_wait(value.holds,elapsed,at_most).unwrap();\n            if verdict==0 {')
    code=code.replace('if elapsed == at_most {','if verdict==1 {')
    code=body(code,'fn ticks(&mut self,',"""
        let mut state=[ticks,0];
        let mut delta=0;
        loop {
            match scenario_k::sc_ticks(&mut state,delta).unwrap(){
                0=>return Ok(state[1]),
                1=>delta=self.advance_one(committed,committed)?,
                _=>unreachable!("successful advances are bounded by the final clock")
            }
        }""")
    code=code.replace('let advanced = tick_after.0.saturating_sub(tick_before.0);','')
    code=code.replace('if advanced == 0 {','let refusal=scenario_k::sc_advance(tick_before.0,tick_after.0,self.sim.is_paused()).unwrap();\n        if refusal!=0 {')
    code=code.replace('return Err(if self.sim.is_paused() {','return Err(if refusal==1 {')
    from adapter.run_policy import policy
    from adapter.session import session
    p.write_text(session(policy(code,body),body)+'\n'+(here/'steps.rs').read_text())

    p=src/'run/types.rs'
    code=p.read_text().replace('inside_view(mut self','inside_view(self').replace('inside_safe_area(mut self','inside_safe_area(self').replace('at_least(mut self','at_least(self')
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
    code=code.replace('fn pin<G: Game>(&self, pin: &Pin, position: usize, report: &mut Report)', 'fn pin<G: Game>(&mut self, pin: &Pin, position: usize, _report: &mut Report)')
    i=code.index('        report.pins.push(PinReport::new(')
    j=code.index('        if pin.world.is_none()',i)
    code=code[:i]+"""        let at=self.pending_pins.len().try_into().unwrap();
        self.pending_pins.push(Default::default());
        assert!(scenario_k::sc_stage_pin(&mut self.pending_pins,at,position as u64,
                                          self.sim.tick().0,world,emitted).unwrap());
"""+code[j:]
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
    code=code[:start]+'''        let mut values=vec![0;self.samples.len()];
        assert!(scenario_k::sc_sample_values(&self.samples,budget.kind as u32,&mut values).unwrap());
        let mut index=[0];
        let result=scenario_k::sc_budget(&values,budget.at_most,exact_game_core::Counters::COUNTED,
                                         budget.kind==BudgetKind::BytesUploaded,&mut index).unwrap();
        if result==2 {
'''+code[end:]
    code=code.replace('if budget.kind != BudgetKind::BytesUploaded && !exact_game_core::Counters::COUNTED {','if result==3 {')
    code=code.replace('let value = worst.value(budget.kind);','let worst=self.samples[index[0] as usize];\n        let value=values[index[0] as usize];')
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
    code=body(code,'pub(super) fn rollback(',(here/'prepare.rs').read_text()+(here/'resim.rs').read_text())
    code=code.replace('fn reserved<T>(ticks: u64)', 'fn reserved<T>(ticks: u64, unchecked: bool)')
    start=code.index('    let capacity = usize::try_from')
    code=code[:start]+'''    match scenario_k::sc_reserve(ticks,usize::MAX as u64,isize::MAX as u64,std::mem::size_of::<T>() as u64).unwrap() {
        1|2 if unchecked=>panic!("capacity overflow"),
        1=>return Err(sc_rollback_message(1,0,"","")),
        2=>return Err(sc_rollback_message(2,0,"","")),
        _=>{}
    }
    let capacity=usize::try_from(ticks).expect("K validated the host index width");
    if unchecked { return Ok(Vec::with_capacity(capacity)); }
'''+code[code.index('    let mut rows',start):]
    code=code[:code.index("    rows.try_reserve_exact")]+'''    rows.try_reserve_exact(capacity).map_err(|_|sc_rollback_message(2,0,"",""))?;
    Ok(rows)
}
'''
    p.write_text(code+(here/'rollback_message.rs').read_text())
    p=src/'run/replay.rs'
    p.write_text(body(p.read_text(),'pub(super) fn record_replay',(here/'recording.rs').read_text())+(here/'replay_message.rs').read_text())
