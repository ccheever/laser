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
    replace('    retirements: VecDeque<u64>,','    state: std::cell::RefCell<canvas_worker::host::Session>,')
    replace('    acknowledgement: Option<(Acknowledgement, CanvasAcknowledgement)>,','    acknowledgement: Option<CanvasAcknowledgement>,')
    replace('    #[cfg(exact_canvas_measure)]\n    work: [usize; 5],','')
    span('        self.retirements.extend','        engine.draw_queue_room','''        if !self.state.get_mut().extend(0,&engine.take_draw_retirements()).unwrap() {
            return Err("canvas retirement capacity".into());
        }
        while self.state.get_mut().count(0).unwrap()!=0 {
            let recorder = self.state.get_mut().front(0).unwrap();
            let status = match self.worker.post(DrawWork::Retire(recorder)) {
                Ok(())=>0,
                Err(TrySendError::Full(_))=>1,
                Err(TrySendError::Disconnected(_))=>2,
            };
            match self.state.get_mut().post(0,recorder,status).unwrap() {
                0 => return Ok(()),
                1 => continue,
                2 => break,
                _ => return Err("canvas retirement mismatch".into()),
            }
        }
''')
    replace('        session.canvas = Some(SessionDrawing {','''        let mut state=canvas_worker::host::Session::new(1).map_err(|_|"canvas owner allocation")?;
        state.create(0).map_err(|_|"canvas owner creation")?;
        if !state.open(0,1,id).unwrap() { return Err("canvas owner refused".into()); }
        session.canvas = Some(SessionDrawing {''')
    replace('            retirements: VecDeque::new(),','            state: std::cell::RefCell::new(state),')
    replace('            #[cfg(exact_canvas_measure)]\n            work: [0; 5],','')
    for index,n in enumerate(['1','1','frame.drawings.len()','row.commands.len()']):
        replace(f'self.work[{index}] += {n};',f'assert!(self.state.get_mut().charge(0,{index},{n} as u64).unwrap());')
    span('        let ack = Acknowledgement::new','        Ok(Some(Frame','''        assert!(self.state.get_mut().publish(0,header.session,header.revision,header.generation as u64,1).unwrap());
        self.acknowledgement=Some(frame.acknowledgement);
''')
    span('    let Some((ack, scoped))','    let engine = &mut session.engine','''    match drawing.state.get_mut().check(0,(*shown).session,(*shown).revision,(*shown).generation as u64).unwrap() {
        1=>return session.record(Err("no Canvas publication awaits presentation".into())),
        2=>return session.record(Err("the Canvas acknowledgement names a different scene".into())),
        _=>{}
    }
    let scoped=drawing.acknowledgement.as_ref().unwrap();
''')
    replace('if verdict != Verdict::Accepted {','if !drawing.state.get_mut().settle(0,verdict==Verdict::Accepted).unwrap() {')
    span('    let session = &*raw.cast::<Session>();\n    let work','\n}', '''    let session = &*raw.cast::<Session>();
    let mut words=[0u64;5];
    assert!(session.canvas.as_ref().unwrap().state.borrow_mut().work(0,&mut words).unwrap());
    for (i,v) in words.into_iter().enumerate(){*out.add(i)=v as usize;}''')
    replace('session.canvas.as_mut().unwrap().work[4] += held.scene.copied_side_rows - before;', 'assert!(session.canvas.as_mut().unwrap().state.get_mut().charge(0,4,(held.scene.copied_side_rows-before) as u64).unwrap());')
    return s
