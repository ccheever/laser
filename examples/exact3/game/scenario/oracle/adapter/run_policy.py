from pathlib import Path
here=Path(__file__).parent

def policy(code,body):
    def splice(a,b,replacement):
        nonlocal code
        begin=code.index(a)
        code=code[:begin]+replacement+code[code.index(b,begin):]
    code=body(code,'fn preflight(',(here/'preflight.rs').read_text())
    code=body(code,'fn save_load<G:',(here/'transfer.rs').read_text())
    code=body(code,'fn view_index(','''
        let ids=self.specs.iter().map(|s|s.id).collect::<Vec<_>>();
        let index=scenario_k::sc_view_index(&ids,id).unwrap();
        (index!=u32::MAX).then_some(index as usize)''')
    code=body(code,'fn camera_refusals(','''
        let mut out=Vec::new();
        for (i,line) in scenario.lines.iter().enumerate(){
            if let Line::Expect(Expect::Look(look))=line{
                let view=self.view_index(look.view);
                let camera=view.is_some_and(|v|self.views[v].camera().is_some());
                let code=scenario_k::sc_validate(15,false,view.is_some(),0,0,true,camera).unwrap();
                if code!=0{out.push(run_text!(code,i+1,look.view));}
            }
        }
        out''')
    splice('        let recorder = scenario','            .then(|| Recorder::start','''        let tags=scenario.lines.iter().map(|line|match line{Line::Step(step)=>step_tag(step),_=>12}).collect::<Vec<_>>();
        let recorder=scenario_k::sc_wants_record(&tags).unwrap()
''')
    splice('            let mut report = scenario.open_refused(format!','            report.refusal_details', '''            let mut report=scenario.open_refused(run_text!(0,refusals.len()));
''')
    splice('        if follow_reference {','\n    }\n\n    fn collect',(here/'after.rs').read_text())
    splice('                format!(\n                    "world is paused at tick','\n            });','''                run_text!(19,tick_after.0)
            }else{run_text!(20,tick_before.0)''')
    splice('                    format!(\n                        "held at tick','\n                );', '                    run_text!(14,self.sim.tick().0,elapsed,value.seen),')
    splice('                    format!(\n                        "last saw','\n                );', '                    run_text!(15,value.seen,self.sim.tick().0,self.sim.tick().0),')
    for old,new in [
        ('format!("start arguments were refused: {e}")','run_text!(22,e)'),
        ('format!("recording refused ({}): {error}", error.code())','run_text!(23,error.code(),error)'),
        ('format!("not run after line {at} failed")','run_text!(10,at)'),
        ('format!("loaded {bytes} save bytes at tick {}", self.sim.tick().0)','run_text!(11,bytes,self.sim.tick().0)'),
        ('format!("capsule {bytes} bytes; no divergence; messages and cues agree")','run_text!(12,bytes)'),
        ('format!("tick {} -> {}", before.0, self.sim.tick().0)','run_text!(13,before.0,self.sim.tick().0)'),
        ('format!("{error}; wait stopped after {elapsed} ticks")','run_text!(16,error,elapsed)'),
        ('if matches!(step, Step::SaveLoad) {','let request=scenario_k::sc_step(step_tag(step)).unwrap();\n        if request==10 {'),
        ('if matches!(step, Step::RecordReplay) {','if request==11 {'),
        ('if let Step::Wait{condition,at_most}=step {return self.wait(condition,*at_most);}', 'if request==8 {let Step::Wait{condition,at_most}=step else{unreachable!()};return self.wait(condition,*at_most);}'),
    ]:
        assert old in code,old
        code=code.replace(old,new)
    code=code.replace('pub(crate) lines: Vec<Line>', 'pub(crate) lines: Lines').replace('lines: Vec::new()', 'lines: Lines::default()')
    return (here/'run_text.rs').read_text()+code.replace('.lines.iter()', '.lines.project().iter()')+(here/'lines.rs').read_text()
