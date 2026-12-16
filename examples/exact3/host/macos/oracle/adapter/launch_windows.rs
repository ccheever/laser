// Keep every byte loan bounded, including the destination after expansion.
// This is a transport threshold. Both paths accept the same set of lists.
pub(crate) const WINDOW: usize = 1 << 20;

pub(crate) fn fits(names: &[String], limit: usize) -> bool {
    names.iter().try_fold(limit, |n, s| n.checked_sub(4)?.checked_sub(s.len())).is_some()
}

pub(crate) fn validate_windows(names: &[String], width: usize) -> bool {
    for name in names {
        let bytes=name.as_bytes();
        let mut parts=bytes.chunks(width);
        if !k::mac_launch_fragment(parts.next().unwrap_or_default(),true).unwrap() { return false; }
        for part in parts {
            if !k::mac_launch_fragment(part,false).unwrap() { return false; }
        }
    }
    // K requests comparisons and handle moves. The cursor advances only
    // for equal incomplete windows. Empty names have already been refused.
    let mut current:Vec<_>=names.iter().map(String::as_bytes).collect();
    let mut next=Vec::with_capacity(current.len());
    let mut state=[0u64;5];
    let mut offset=0;
    loop {
        let window=|i:u64| {
            let bytes=current.get(i as usize).copied().unwrap_or_default();
            let remaining=bytes.get(offset..).unwrap_or_default();
            (&remaining[..remaining.len().min(width)],remaining.len()<=width)
        };
        let (a,last_a)=window(state[2]);
        let (b,last_b)=window(state[3]);
        match k::mac_launch_merge(names.len() as u64,a,b,true,last_a,last_b,&mut state).unwrap() {
            1=>{}
            2=>next.push(current[state[4] as usize]),
            3=>{
                assert_eq!(next.len(),current.len());
                std::mem::swap(&mut current,&mut next);
                next.clear();
            }
            4=>return true,
            5=>{offset+=width; continue;}
            6=>return false,
            _=>panic!("invalid launch merge"),
        }
        offset=0;
    }
}

pub(crate) fn launch_windows(template: String, names: &[String], width: usize) -> String {
    let range=k::mac_launch_slot(template.as_bytes()).unwrap();
    assert_ne!(range,0);
    let start=(range>>32) as usize;
    let end=start+range as u32 as usize;
    let mut result=template[..start].to_owned();
    result.push_str(&render(|dst| k::mac_launch_piece(1,&[],true,true,dst)));
    for name in names {
        let chunks=name.as_bytes().chunks(width);
        let count=chunks.len();
        for (i,part) in chunks.enumerate() {
            result.push_str(&render(|dst| k::mac_launch_piece(2,part,i==0,i+1==count,dst)));
        }
    }
    result.push_str(&render(|dst| k::mac_launch_piece(3,&[],true,true,dst)));
    result.push_str(&template[end..]);
    result
}

// Directory names and their error messages can themselves exceed a loan.
// Assemble bytes before decoding so a boundary may bisect a UTF-8 scalar.
pub(crate) fn launch_text(value: &str, error: Option<(u32,&str)>, width: usize) -> String {
    let chunks=value.as_bytes().chunks(width);
    let count=chunks.len();
    let mut result=Vec::new();
    for (i,part) in chunks.enumerate() {
        let write=|dst:&mut [u8]| match error {
            None=>k::mac_launch_path(part,i==0,i+1==count,dst),
            Some((code,detail))=>k::mac_launch_message(code,part,detail.as_bytes(),i==0,i+1==count,dst),
        }.unwrap() as usize;
        let start=result.len();
        let len=write(&mut []);
        result.resize(start+len,0);
        assert_eq!(write(&mut result[start..]),len);
    }
    String::from_utf8(result).unwrap()
}
