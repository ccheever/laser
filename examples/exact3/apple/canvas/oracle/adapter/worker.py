from pathlib import Path
def worker(s,work):
    def replace(old,new):
        nonlocal s
        assert s.count(old)==1, old
        s=s.replace(old,new)
    def span(start,end,replacement):
        a=s.index(start)
        b=s.index(end,a)
        replace(s[a:b],replacement)
    replace('pub type Interim = CoreDrawing;',f'''#[path="{work}/workerabi/worker.rs"]
#[allow(dead_code,unused_imports)]
mod canvas_worker;
#[link(name="apple_canvas_worker",kind="static")]
extern "C" {{}}
pub type Interim = CoreDrawing;''')
    replace('    collections::VecDeque,','')
    replace('type WakeCallback =',Path(__file__).with_name('message.rs').read_text()+'\n'+'type WakeCallback =')
    replace('format!("UIKit cannot present Canvas surface `{name}`; register its 2D drawer and rebuild")','canvas_message(4,0,name)')
    replace('format!("read canvas-drawers.json: {error}; rebuild the app")','canvas_message(5,0,&error.to_string())')
    replace('.ok_or("the canvas host needs an app bundle")?', '.ok_or_else(||canvas_message(9,0,""))?')
    span('format!(\n            "Canvas presentation',')));','canvas_message(3,verdict as u32,""')
    span('format!(\n                "image size',')),','canvas_message(2,reason as u32,""')
    replace('    retirements: VecDeque<u64>,','    state: std::cell::RefCell<canvas_worker::host::Session>,')
    replace('    acknowledgement: Option<(Acknowledgement, CanvasAcknowledgement)>,','    acknowledgement: Option<CanvasAcknowledgement>,')
    replace('    #[cfg(exact_canvas_measure)]\n    work: [usize; 5],','')
    span('    fn pump(', '    fn take(', Path(__file__).with_name('charge.rs').read_text()+'\n'+Path(__file__).with_name('pump.rs').read_text()+'\n')
    replace('        session.canvas = Some(SessionDrawing {','''        let mut state=canvas_worker::host::Session::new(1).map_err(|_|"canvas owner allocation")?;
        state.create(0).map_err(|_|"canvas owner creation")?;
        if !state.open(0,1,id).unwrap() { return Err("canvas owner refused".into()); }
        session.canvas = Some(SessionDrawing {''')
    replace('            retirements: VecDeque::new(),','            state: std::cell::RefCell::new(state),')
    replace('            #[cfg(exact_canvas_measure)]\n            work: [0; 5],','')
    for index,n in enumerate(['frame.drawings.len()','row.commands.len()'],2):
        replace(f'self.work[{index}] += {n};',f'self.charge({index},{n});')
    span('        let ack = Acknowledgement::new','        Ok(Some(Frame','''        assert!(self.state.get_mut().publish(0,header.session,header.revision,header.generation as u64,1).unwrap());
        self.acknowledgement=Some(frame.acknowledgement);
''')
    span('    let Some((ack, scoped))','    let engine = &mut session.engine','''    match drawing.state.get_mut().check(0,(*shown).session,(*shown).revision,(*shown).generation as u64).unwrap() {
        1=>return session.record(Err(canvas_message(6,0,""))),
        2=>return session.record(Err(canvas_message(7,0,""))),
        _=>{}
    }
    let scoped=drawing.acknowledgement.as_ref().unwrap();
''')
    replace('if verdict != Verdict::Accepted {','if !drawing.state.get_mut().settle(0,verdict==Verdict::Accepted).unwrap() {')
    span('    let session = &*raw.cast::<Session>();\n    let work','\n}', '''    let session = &*raw.cast::<Session>();
    let mut words=[0u64;5];
    assert!(session.canvas.as_ref().unwrap().state.borrow_mut().work(0,&mut words).unwrap());
    for (i,v) in words.into_iter().enumerate(){*out.add(i)=v as usize;}''')
    replace('session.canvas.as_mut().unwrap().work[4] += held.scene.copied_side_rows - before;', 'session.canvas.as_mut().unwrap().charge(4,held.scene.copied_side_rows-before);')
    return s
