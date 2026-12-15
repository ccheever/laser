from pathlib import Path


def native_range(text,replace):
    here=Path(__file__).parent
    a=text.index("        if !range.has_entries()?")
    b=text.index("        let bounds =",a)
    text=text[:a]+"""        let (lower,lo)=side(range.lo);
        let (upper,hi)=side(range.hi);
        match k::sw_scan_open(lo,hi,lower,upper,range.limit as u64).unwrap(){
            0=>return Ok(()),
            1=>(),
            code @ 11..=12=>return crate::reads::read_key(code-10,lo),
            code @ 21..=22=>return crate::reads::read_key(code-20,hi),
            _=>unreachable!()
        }
"""+text[b:]
    a=text.index("        // The window's bounds in rows")
    b=text.index("\n    }",a)
    text=text[:a]+(here/"native_range.rs").read_text()+text[b:]
    text=replace(text,"visit_held",(here/"native_visit.rs").read_text())
    return replace(text,"hold","""let mut s=[0;9];
        s[4]=self.rows.len() as u64;
        s[5]=self.bytes;
        s[6]=self.keys;
        s[7]=self.apart as u64;
        assert!(k::sw_range_hold(&mut s,key.len() as u64,bytes,pointer).unwrap());
        (self.bytes,self.keys,self.apart)=(s[5],s[6],s[7] as usize);
        self.rows.push((key.to_vec(),value.to_vec(),pointer));""")
