// Shorten the transport in differential builds to exercise the exact
// continuation paths without needing a multi-gigabyte source file.
pub const LIMIT: usize = if cfg!(gdr_fragment_test) { 6 } else { 1 << 20 };

// Only used for fixed vocabulary lookups. No spelling in those tables is
// 64 bytes long. Retain a mismatching length for every longer spelling.
pub fn token(s: &str) -> &[u8] { &s.as_bytes()[..s.len().min(64)] }

fn split(s: &str) -> (&str,&str) {
    s.split_at(s.floor_char_boundary(s.len().min(LIMIT)))
}

pub fn id(s: &str) -> u64 {
    let (head,rest)=split(s);
    rest.as_bytes().chunks(LIMIT).fold(gdr::gdr_id(head.as_bytes()).unwrap(),
        |h,p|gdr::gd_fnv(h,p).unwrap())
}

pub fn fingerprint(s: &str, variant: &str) -> u64 {
    if s.len()<=LIMIT && variant.len()<=LIMIT {
        return gdr::gdr_print(s.as_bytes(),variant.as_bytes()).unwrap();
    }
    let h=gdr::gd_fnv(id(s),b"::").unwrap();
    variant.as_bytes().chunks(LIMIT).fold(h,|h,p|gdr::gd_fnv(h,p).unwrap())
}

pub fn asset(path:&str,kind:u32,code:u32,line:u32,len:u32)->gdr::GdrAsset {
    if path.len()<=LIMIT {
        return gdr::gdr_asset(path.as_bytes(),kind,code,line,0,len,len).unwrap();
    }
    let row=gdr::gdr_asset(b"",kind,code,line,0,len,len).unwrap();
    let mut state=gdr::GdrHash::default();
    for (i,bytes) in path.as_bytes().chunks(LIMIT).enumerate() {
        state=gdr::gdr_fragment(&state,bytes,i==0).unwrap();
    }
    gdr::gdr_finish_asset(&state,&row).unwrap()
}

pub fn package(mut s: &str) -> String {
    let mut result=String::new();
    while !s.is_empty() {
        let (part,rest)=split(s);
        let mut dst=vec![0;part.len()*4];
        let n=gdr::gdr_package(part.as_bytes(),&mut dst).unwrap();
        result.push_str(std::str::from_utf8(&dst[..usize::try_from(n).unwrap()]).unwrap());
        s=rest;
    }
    result
}

pub fn description(s: &str) -> Option<u64> {
    let mut parts=s.as_bytes().chunks(LIMIT);
    let mut p=gdr::gdr_description(parts.next().unwrap_or_default()).unwrap();
    for part in parts {
        if p.code!=0 { return None; }
        p=gdr::gdr_digits(p.value,part).unwrap();
    }
    (p.code==0).then_some(p.value)
}
