include!(env!("BINDINGS"));
pub use ffi::*;

// Each loan has a u32 element count. A size hint, including the
// route owner's workspace multiplier, may exceed the needed length.
pub fn loan_size(count: usize, stride: usize) -> usize {
    count.saturating_mul(stride).min(u32::MAX as usize)
}

pub fn next_size(len: usize) -> Option<usize> {
    let next=loan_size(len,2).max(1);
    (next>len).then_some(next)
}

pub fn write(name: &str, len: usize, mut f: impl FnMut(&mut [u8])->Result<i64,LaserError>) -> Result<String,i64> {
    let mut v=vec![0;loan_size(len,1)];
    loop {
        let n=f(&mut v).expect("Laser K routing trap");
        if n == -1 {
            v.resize(next_size(v.len()).ok_or(-1_i64)?,0);
            continue;
        }
        if let Ok(trace)=std::env::var("WEB_ROUTING_TRACE") {
            use std::io::Write;
            let mut file=std::fs::OpenOptions::new().create(true).append(true).open(trace).unwrap();
            let line=format!("{}\t{}\t{n}\n",std::thread::current().name().unwrap_or("-"),name);
            file.write_all(line.as_bytes()).unwrap();
        }
        if n<0 { return Err(n) }
        assert!(n as usize<=v.len());
        v.truncate(n as usize);
        return Ok(String::from_utf8(v).unwrap());
    }
}

// Record the first actual K completion on each thread for each binding.
// Formatting and retry counts are kept separately in write().
fn completed(name:&'static str, _:usize) {
    use std::io::Write;
    thread_local! {
        static SEEN:std::cell::RefCell<std::collections::HashSet<&'static str>>=Default::default();
    }
    if !SEEN.with(|seen|seen.borrow_mut().insert(name)) {return}
    if let Ok(trace)=std::env::var("WEB_ROUTING_TRACE"){
        let mut file=std::fs::OpenOptions::new().create(true).append(true).open(trace).unwrap();
        let line=format!("{}\t{}\tffi\n",std::thread::current().name().unwrap_or("-"),name);
        file.write_all(line.as_bytes()).unwrap();
    }
}

// Bound every byte loan independently. Windows may split UTF-8. Only the
// final assembled buffer is decoded. The public callers supply valid str.
pub const WINDOW: usize=1024*1024;

pub fn link_chunks(raw:&str,router:bool,collect:bool,width:usize)->Result<(String,usize,usize,bool),i64>{
    let mut state=[0_u64;8];
    let mut output=Vec::new();
    let mut buffer=vec![0;width.min(raw.len())];
    for piece in raw.as_bytes().chunks(width) {
        let n=web_routing_link_piece(piece,router as u8,&mut state,&mut buffer).unwrap();
        if n<0 {return Err(n)}
        if collect {output.extend_from_slice(&buffer[..n as usize]);}
        if state[5]!=0 {break}
    }
    if state[1]!=0 {output.truncate((state[2]+1-state[1]) as usize);}
    Ok((String::from_utf8(output).map_err(|_|-2_i64)?,state[6] as usize,state[0] as usize,state[7]!=0))
}

fn append_piece(out:&mut Vec<u8>,data:&[u8],flags:u32)->Result<(),i64>{
    let start=out.len();
    out.resize(start+data.len()+2,0);
    let n=web_routing_fragment(data,flags,&mut out[start..]).unwrap();
    if n<0 {return Err(n)}
    out.truncate(start+n as usize);
    Ok(())
}

pub fn list_chunks(rows:&[String],width:usize)->Result<Vec<u8>,i64>{
    let mut out=Vec::new();
    if rows.is_empty(){append_piece(&mut out,&[],5)?;}
    for (i,row) in rows.iter().enumerate(){
        let windows=row.as_bytes().chunks(width);
        let count=windows.len();
        for (j,part) in windows.enumerate(){
            let flags=((j==0) as u32) << ((i!=0) as u32) | (((i+1==rows.len() && j+1==count) as u32)<<2);
            append_piece(&mut out,part,flags)?;
        }
    }
    Ok(out)
}

// The delimiters are fixed web template keys. K chooses both the commit
// point and which bytes to keep. A replacement never re-enters the scan.
pub fn cut_chunks(s:&str,key:&str,yes:bool,replacement:Option<&str>,width:usize)->Result<String,i64>{
    let mut state=[0;3];
    let mut rest=s.as_bytes();
    let mut output=Vec::new();
    let width=width.max(10).max(key.len()+5);
    loop {
        let last=rest.len()<=width;
        let window=&rest[..rest.len().min(width)];
        let flags=last as u32 | (yes as u32)<<1 | (replacement.is_some() as u32)<<2;
        let n=web_routing_cut(window,key.as_bytes(),flags,&mut state).unwrap();
        if n<0 {return Err(n)}
        if state[1]==0 && !rest.is_empty() {return Err(-3)}
        output.extend_from_slice(&window[..n as usize]);
        if state[2]!=0 {
            for value in replacement.unwrap().as_bytes().chunks(width){append_piece(&mut output,value,0)?;}
        }
        rest=&rest[state[1] as usize..];
        if rest.is_empty() {break}
    }
    String::from_utf8(output).map_err(|_|-2)
}

// Static writer templates use numbered NUL-delimited handles in place
// of opaque JS fields. No substituted bytes are interpreted as handles.
pub fn expand_slots(mut draft:&[u8],fields:&[&str],width:usize)->Result<String,i64>{
    let mut out=Vec::new();
    while !draft.is_empty(){
        let mut info=[0;2];
        let n=web_routing_next_slot(draft,fields.len().try_into().map_err(|_|-1_i64)?,&mut info).unwrap();
        if n<0 {return Err(n)}
        if info[0]==0 {return Err(-3)}
        out.extend_from_slice(&draft[..n as usize]);
        if info[1]!=0 {
            for bytes in fields[info[1] as usize-1].as_bytes().chunks(width) {
                append_piece(&mut out,bytes,0)?;
            }
        }
        draft=&draft[info[0] as usize..];
    }
    String::from_utf8(out).map_err(|_|-2)
}

pub fn pair(name:&str,a:&str,b:&str,extra:usize,mut render:impl FnMut(&[u8],&[u8],&mut [u8])->Result<i64,LaserError>)->Result<String,i64>{
    if a.len()+b.len()+extra<=WINDOW {
        return write(name,a.len()+b.len()+extra,|dst|render(a.as_bytes(),b.as_bytes(),dst))
    }
    let draft=write(name,extra+6,|dst|render(b"\x001\x00",b"\x002\x00",dst))?;
    expand_slots(draft.as_bytes(),&[a,b],WINDOW)
}

pub fn launch_text(flags:u32,fields:&[&str],rows:&[u32],meta:&mut [u32],width:usize)->Result<(String,String),String>{
    let segmented=fields.iter().map(|s|s.len()).sum::<usize>()>width;
    let (text,ends)=if segmented {
        // K examines the name and origins directly. All other fields are
        // opaque and only their presence and position enter the draft.
        let mut origin=4;
        let mut iter=rows.chunks_exact(4);
        let mut text=String::new();
        let mut ends=vec![0];
        for (i,item) in fields.iter().enumerate() {
            if i==0 || i==origin {
                text.push_str(item);
                if i!=0 {origin+=3+iter.next().unwrap()[3] as usize;}
            }else if !item.is_empty(){
                text.push_str(&format!("\0{}\0",i+1));
            }
            ends.push(text.len().try_into().map_err(|_|"launch key table exceeds ABI")?);
        }
        (text,ends)
    }else{
        let mut text=String::new();
        let mut ends=vec![0];
        for field in fields {text.push_str(field);ends.push(text.len().try_into().unwrap());}
        (text,ends)
    };
    let mut html=write("document",text.len()+4096,|dst|web_routing_document(flags,text.as_bytes(),&ends,rows,meta,dst))
        .map_err(|_|"invalid launch draft")?;
    let preconnect=html.split_off(meta[0] as usize);
    assert_eq!(preconnect.len(),meta[1] as usize);
    if segmented {html=expand_slots(html.as_bytes(),&fields,width).map_err(|_|"invalid launch field")?;}
    Ok((html,preconnect))
}

// The only cross-window dependency is the closing script delimiter.
// Preserve a UTF-8 suffix wider than it and ask the same K writer about
// every insertion. Committed prefixes never enter another scan.
pub fn splice(name:&str,script:&str,addition:&str,required:u8)->Result<String,i64>{
    let render=|s:&str,t:&str|write(name,s.len()+t.len(),|dst|
        web_routing_splice(s.as_bytes(),t.as_bytes(),required,dst));
    if script.len()+addition.len()<=WINDOW {return render(script,addition)}
    let mut out=Vec::new();
    let mut input=addition;
    let mut pending=script.to_owned();
    loop {
        let mut at=pending.len().saturating_sub(64);
        while !pending.is_char_boundary(at){at-=1}
        for part in pending.as_bytes()[..at].chunks(WINDOW){append_piece(&mut out,part,0)?;}
        let mut n=input.len().min(WINDOW);
        while !input.is_char_boundary(n){n-=1}
        pending=render(&pending[at..],&input[..n])?;
        input=&input[n..];
        if input.is_empty(){
            out.extend_from_slice(pending.as_bytes());
            return String::from_utf8(out).map_err(|_|-2);
        }
    }
}
