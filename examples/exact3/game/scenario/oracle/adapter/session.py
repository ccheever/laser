from pathlib import Path
here=Path(__file__).parent

def session(code,body):
    start=code.index('        sim.hold_confirmation();')
    code=code[:start]+(here/'initialize.rs').read_text()+code[code.index('        Ok(Self {',start):]
    code=body(code,'fn run<G: Game>(mut self,',(here/'execute.rs').read_text())
    code=body(code,'    fn input(&mut self,',"""
        let event=InputEvent{at:self.sim.tick(),player,kind};
        let mut phase=0;
        let mut error=None;
        loop{
            phase=scenario_k::sc_enqueue(phase,self.reference.is_some(),error.is_none()).unwrap();
            let sim=match phase{
                0=>return Ok(()),
                1=>&mut self.sim,
                2=>self.reference.as_mut().unwrap(),
                3=>return Err(error.unwrap()),
                _=>unreachable!()
            };
            error=sim.input(event.clone()).err().map(|e|e.to_string());
        }""")
    code=body(code,'    fn pointer(', """
        let i=self.view_index(view).ok_or_else(||crate::drive::sc_drive_message(4,view as u64,"",""))?;
        self.input(player,InputKind::Pointer(self.specs[i].spec().pointer(phase,point)))""")
    return body(code,'fn journal_entry(', """
    let (cue,replayed)=match outbound{
        Outbound::Message(m)=>return JournalEntry::message(m),
        Outbound::Cue(c)=>(c,false),Outbound::Replayed(c)=>(c,true)
    };
    let ids=cue_names.iter().map(|row|row.0).collect::<Vec<_>>();
    let mut hex=[0;18];
    let i=scenario_k::sc_cue_name(&ids,cue.key.kind,&mut hex).unwrap() as usize;
    let name=if i==ids.len(){String::from_utf8(hex.to_vec()).unwrap()}else{cue_names[i].1.clone()};
    JournalEntry::cue(name,cue,replayed)""")
