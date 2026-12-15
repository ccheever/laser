// Inspect the first scalar after a valid prefix and also validate the
// complete slice. The valid prefix is non-ASCII so positions count bytes.
fn utf8_edges() -> Vec<Vec<u8>> {
    let mut inputs = Vec::new();
    for lead in [0x80,0xbf,0xc0,0xc1,0xc2,0xdf,0xe0,0xed,0xef,0xf0,0xf4,0xf5,0xff] {
        for second in [0x7f,0x80,0x8f,0x90,0x9f,0xa0,0xbf,0xc0] {
            let mut s=vec![lead,second];
            if lead>=0xe0 {s.push(0xbf);}
            if lead>=0xf0 {s.push(0xbf);}
            inputs.push(s);
        }
    }
    for lead in 0xf5..=0xff {inputs.push(vec![lead]);}
    for item in [&[0xc2,0x80][..], &[0xe0,0xa0,0x80], &[0xf0,0x90,0x80,0x80],
                 &[0xf4,0x8f,0xbf,0xbf], &[0xed,0x9f,0xbf]] {
        for n in 1..item.len() {
            inputs.push(item[..n].to_vec());
            for &bad in &[0,127,192,255] {
                let mut wrong=item.to_vec();
                wrong[n]=bad;
                inputs.push(wrong);
            }
        }
    }
    inputs
}

fn utf8_result(s:&[u8]) -> (u64,u64) {
    let check = std::str::from_utf8(s);
    let valid = check.map_or_else(|e|e.valid_up_to() as u64 | ((e.error_len().unwrap_or(0) as u64)<<32),
                                  |v|v.len() as u64);
    let first = match std::str::from_utf8(&s[2..]) {
        Err(e) if e.valid_up_to()==0 => 0xffffffff | ((e.error_len().unwrap_or(0) as u64)<<32),
        _ => {
            let c=std::str::from_utf8(&s[2..valid as u32 as usize]).unwrap().chars().next().unwrap();
            (((2+c.len_utf8()) as u64)<<32) | c as u64
        }
    };
    (valid,first)
}
