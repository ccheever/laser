"""Argument projections for the byte codec, including multi-window inputs."""


def adapt(text, forward):
    text = forward(text, {
        "default": "Self(k::sw_a_initial().unwrap())",
        "word": """let loan = word_loan(bytes,at,N)?;
            let mut dst=[0;N];
            k::sw_word(loan,0,&mut dst).unwrap().then_some(dst)""",
        "u32_at": """let mut v=[0];
            k::sw_a_u32_at(word_loan(bytes,at,4)?,0,&mut v).unwrap().then_some(v[0])""",
        "u64_at": """let mut v=[0];
            k::sw_a_u64_at(word_loan(bytes,at,8)?,0,&mut v).unwrap().then_some(v[0])""",
        "kind": "k::outcome(k::sw_kind(&bytes[..bytes.len().min(16)]).unwrap())",
        "decode_entry": """let mut f=[0;2];
            let prefix=&bytes[..bytes.len().min(ENTRY_HEADER + u16::MAX as usize)];
            let n=k::sw_a_decode_extent(prefix,bytes.len() as u64,&mut f).unwrap() as usize;
            if n==0 {return None;}
            let key_end=ENTRY_HEADER+f[0] as usize;
            let fields=(&bytes[ENTRY_HEADER..key_end],(f[1]!=u32::MAX).then(|| &bytes[key_end..n]));
            *bytes=&bytes[n..];
            Some(fields)""",
        "encode_entry": """let pos=out.len();
            let v=value.unwrap_or_default();
            let n=k::sw_a_reserve(key.len() as u64,v.len() as u64,value.is_none()).unwrap() as usize;
            out.resize(pos+n,0);
            if n<=u32::MAX as usize {
                assert_eq!(k::sw_encode_entry(key,v,value.is_none(),&mut out[pos..]).unwrap() as usize,n);
            } else {
                out[pos..pos+ENTRY_HEADER].copy_from_slice(&entry_header(key,value));
                let (kd,vd)=out[pos+ENTRY_HEADER..].split_at_mut(key.len());
                copy_loan(key,kd);
                copy_loan(v,vd);
            }""",
    })
    text = text.replace("self.0=!k::sw_checksum(!self.0,bytes).unwrap();",
        "for piece in windows(bytes) { self.0=k::sw_a_scalar(self.0,piece).unwrap(); }")
    text = text.replace("sum.0=!k::sw_wide_update(tables,!sum.0,&bytes[..split]).unwrap();",
        "for piece in windows(&bytes[..split]) { sum.0=k::sw_a_wide(tables,sum.0,piece).unwrap(); }")
    text = text.replace("self.0=!u32::try_from(k::sw_extend(!self.0,bytes,&mut out[start..]).unwrap()).unwrap();",
        """let mut dst=&mut out[start..];
            for piece in windows(bytes) {
                let (part,tail)=dst.split_at_mut(piece.len());
                self.0=u32::try_from(k::sw_a_extend(self.0,piece,part).unwrap()).unwrap();
                dst=tail;
            }""")
    text=text.replace('use native::{checksum, checksum_by, crc32_instructions};',
                      'use native::{checksum, checksum_by, crc32_instructions, stream};')
    text=text.replace("c.set(m.map(|v|v as usize));", "publish_meter(c.get()[form] as u64,m[form]); c.set(m.map(|v|v as usize));")
    return text + """
// Rust selects the overflow policy for this compilation. On a K carry,
// execute a single overflowing operation under exactly that policy
// before the caller can publish the new counter.
pub(crate) fn publish_meter(before:u64, after:u64)->u64 {
    if k::sw_a_carry(before,after).unwrap() {
        let _ = std::hint::black_box(u64::MAX) + 1;
    }
    after
}

fn word_loan(bytes:&[u8], at:usize, len:usize) -> Option<&[u8]> {
    k::sw_a_word_fits(bytes.len() as u64,at as u64,len as u64).unwrap().then(||&bytes[at..at+len])
}

pub(crate) fn windows(bytes:&[u8]) -> impl Iterator<Item=&[u8]> {
    let n=k::sw_a_window(bytes.len() as u64).unwrap() as usize;
    bytes.chunks(n.max(1))
}

fn copy_loan(bytes:&[u8], mut dst:&mut [u8]) {
    for piece in windows(bytes) {
        let (part,tail)=dst.split_at_mut(piece.len());
        assert!(k::sw_a_copy(piece,part).unwrap());
        dst=tail;
    }
}
"""
