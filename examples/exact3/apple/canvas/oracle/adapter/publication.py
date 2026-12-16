from pathlib import Path
def publication(s):
    def span(start,end,body):
        nonlocal s
        i=s.index(start)
        s=s[:i]+body+s[s.index(end,i):]
    span('        let mut rows = Vec::with_capacity(frame.drawings.len());','        let header = frame.scene.header;',Path(__file__).with_suffix('.rs').read_text())
    span('#[repr(C)]\n#[derive(Clone, Copy)]\npub struct RowInfo','    drawing_only: bool,','''pub type RowInfo = k::AppleRowInfo;
struct Frame {
    scene: Revision,
    rows: Vec<RowInfo>,
    views: Vec<k::AppleCanvasView>,
    commands: Vec<Command>,
    messages: Vec<u8>,
''')
    span('    let row = &(&*raw.cast::<Frame>())','\n}', '''    let frame=&*raw.cast::<Frame>();
    let view=frame.views[index];
    *meta=frame.rows[index];
    *count=view.count as usize;
    frame.commands.as_ptr().add(view.first as usize)''')
    span('    let error = &(&*raw.cast::<Frame>())','\n}', '''    let frame=&*raw.cast::<Frame>();
    let view=frame.views[index];
    *count=view.len as usize;
    frame.messages.as_ptr().add(view.start as usize)''')
    return s.replace('            rows,\n            drawing_only,','            rows,views,commands,messages,\n            drawing_only,').replace('lower, records','records').replace('DrawBox, DrawFailure','DrawFailure')
