from pathlib import Path
def publication(s):
    def span(start,end,body):
        nonlocal s
        i=s.index(start)
        s=s[:i]+body+s[s.index(end,i):]
    span('        let mut rows = Vec::with_capacity(frame.drawings.len());','        let header = frame.scene.header;',Path(__file__).with_suffix('.rs').read_text())
    span('#[repr(C)]\n#[derive(Clone, Copy)]\npub struct RowInfo','/// # Safety\n/// The caller transfers','''pub type RowInfo = k::AppleRowInfo;
struct Frame {
    scene: Box<Revision>,
    loan: std::sync::Mutex<canvas_worker::host::Session>,
    commands: Vec<Command>,
    messages: Vec<u8>,
}

impl Frame {
    fn words(&self,index:usize)->[u64;12] {
        let mut words=[0;12];
        assert!(self.loan.lock().unwrap().read(0,index.try_into().unwrap(),&mut words).unwrap());
        words
    }
}
impl Drop for Frame {
    fn drop(&mut self) {
        let h=self.scene.header;
        let handle=std::ptr::from_ref(self.scene.as_ref()) as u64;
        assert!(self.loan.get_mut().unwrap().release(0,h.session,h.revision,h.generation as u64,handle).unwrap());
    }
}
impl Drop for SessionDrawing {
    fn drop(&mut self) {
        assert!(self.state.get_mut().close(0).unwrap());
    }
}

''')
    span('    *count = frame.rows.len();','\n}', '''    let h=frame.scene.header;
    let scene=ptr::from_ref(frame.scene.as_ref());
    let value=frame.loan.lock().unwrap().scene(0,h.session,h.revision,h.generation as u64,scene as u64).unwrap();
    assert!(value>=0);
    *count=(value>>1) as usize;
    *drawing_only=(value&1)!=0;
    scene.cast()''')
    span('    let row = &(&*raw.cast::<Frame>())','\n}', '''    let frame=&*raw.cast::<Frame>();
    let w=frame.words(index);
    *meta=k::AppleRowInfo{node:w[0] as u32,generation:w[1] as u32,x:w[2] as u32,y:w[3] as u32,
        width:w[4] as u32,height:w[5] as u32,scale:w[6],reset:w[7] as u32};
    *count=w[9] as usize;
    frame.commands.as_ptr().add(w[8] as usize)''')
    span('    let error = &(&*raw.cast::<Frame>())','\n}', '''    let frame=&*raw.cast::<Frame>();
    let w=frame.words(index);
    *count=w[11] as usize;
    frame.messages.as_ptr().add(w[10] as usize)''')
    return s.replace('let header = frame.scene.header;', 'let header = scene.header;').replace('            scene: frame.scene,\n            rows,\n            drawing_only,','            scene,loan:std::sync::Mutex::new(loan),commands,messages,').replace('lower, records','records').replace('DrawBox, DrawFailure','DrawFailure')
