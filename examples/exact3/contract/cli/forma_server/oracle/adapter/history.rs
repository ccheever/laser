// Values crossing this boundary live for the duration of the call.
// Only the generated host session persists across requests.
use crate::fs_history::host::Session;

fn history(name: String) -> Session {
    let mut h = Session::new(258).unwrap();
    h.create(0).unwrap();
    assert!(h.start(0, name.as_bytes()).unwrap());
    h
}

fn name_of(history: &mut Session, slot: u32) -> String {
    // PID, hexadecimal nanoseconds, decimal u64 and fixed affixes.
    let mut dst = [0u8; 96];
    let answer = history.issue(0, slot, &mut dst).unwrap();
    let retired = (answer >> 32) as u32;
    if retired != 0 { history.destroy(retired).unwrap(); }
    let n = answer as u32;
    assert_ne!(n, 0);
    String::from_utf8(dst[..n as usize].to_vec()).unwrap()
}

fn hold(history: &mut Session, after: &[(String,String)], files: &[(String,String,Vec<Op>)]) -> String {
    let slot = history.vacant(0).unwrap();
    history.create(slot).unwrap();
    let mut put = |kind, line, remove, newline, text: &str| {
        assert!(history.append(slot, kind, line, remove, newline, text.as_bytes()).unwrap());
    };
    for (file, digest) in after {
        put(0,0,0,0,file);
        put(1,0,0,0,digest);
    }
    for (file,_,ops) in files {
        for op in ops {
            let Op::Restore { line, remove, newline, lines } = op else { unreachable!("expected a restore") };
            put(2,*line,*remove,u32::from(*newline),file);
            for text in lines { put(3,0,0,0,text); }
        }
    }
    name_of(history,slot)
}

fn borrow_inverse(history: &mut Session, id: &str) -> Option<Issued> {
    let slot = history.select(0,id.as_bytes(),false).unwrap();
    if slot==0 { return None; }
    let mut issued=Issued { after: Vec::new(), ops: Vec::new() };
    let mut meta = [0;5];
    let mut data = vec![0;64];
    let mut i = 0;
    loop {
        match history.read_part(slot,i,&mut meta,&mut data).unwrap() {
            0 => return Some(issued),
            2 => { data.resize(meta[4] as usize,0); continue; }
            1 => (),
            _ => unreachable!(),
        }
        let [kind,line,remove,newline,n]=meta;
        let value=String::from_utf8(data[..n as usize].to_vec()).unwrap();
        match kind {
            0 => issued.after.push((value,String::new())),
            1 => issued.after.last_mut().unwrap().1=value,
            2 => issued.ops.push((value,Op::Restore{line,remove,lines: Vec::new(),newline:newline!=0})),
            3 => {
                let Op::Restore{lines,..}=&mut issued.ops.last_mut().unwrap().1 else { unreachable!() };
                lines.push(value);
            }
            _ => unreachable!(),
        }
        i+=1;
    }
}

fn consume_inverse(history: &mut Session, id: &str) {
    let slot=history.select(0,id.as_bytes(),true).unwrap();
    if slot!=0 { history.destroy(slot).unwrap(); }
}
