use contract_syntax::grammar_table as gt;
mod k {
    include!(concat!(env!("K_ABI"), "/syntax.rs"));
}

fn units() {
    let mut cases: Vec<String> = gt::KNOWN_UNITS.iter().map(|s| s.to_string()).collect();
    for word in ["", "c", "x", "%", "px-", "Px", "🙂", "\0", "ms\0", "s "] {
        cases.push(word.to_string());
    }
    let mut state = 0x1223u32;
    for _ in 0..1000 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        cases.push((0..state % 6).map(|i| (b'a' + ((state >> (i * 4)) % 26) as u8) as char).collect());
    }
    for word in &cases {
        let expected = gt::known_unit_static(word)
            .map(|w| gt::KNOWN_UNITS.iter().position(|u| *u == w).unwrap() as u32)
            .unwrap_or(u32::MAX);
        assert_eq!(k::cs_known_unit_static(word.as_bytes()).unwrap(), expected, "{word:?}");
    }
    println!("{} matched unit queries", cases.len());
}

use contract_syntax::HOST_COMMANDS;


fn tables() {
    let tables = [
        gt::KEYWORDS, gt::TOP_LEVEL_KEYWORDS, gt::KNOWN_UNITS, gt::OPERATORS,
        gt::CONTINUATION_OPERATORS, gt::STATE_PSEUDOS, gt::PART_PSEUDOS, HOST_COMMANDS
    ];
    for (id, table) in tables.into_iter().enumerate() {
        let expected = table.join("\0") + "\0";
        let mut bytes = vec![0xa5; expected.len()+1];
        assert_eq!(k::cs_grammar_table(id as u32, &mut bytes[..expected.len()-1]).unwrap(), u32::MAX);
        assert!(bytes.iter().all(|&b| b==0xa5));
        assert_eq!(k::cs_grammar_table(id as u32, &mut bytes).unwrap() as usize, expected.len());
        assert_eq!(&bytes[..expected.len()],expected.as_bytes());
        assert_eq!(bytes[expected.len()],0xa5);
        for &word in table {
            assert_eq!(k::cs_is_top_level_keyword(word.as_bytes()).unwrap(),gt::is_top_level_keyword(word));
            assert_eq!(k::cs_is_known_unit(word.as_bytes()).unwrap(),gt::is_known_unit(word));
        }
    }
    for word in gt::KNOWN_UNITS.iter().chain(&["xx","%","s-","0px",""]) {
        for number in ["","1.0","001","1e-2","x.1","🙂1"] {
            let input=format!("{number}{word}");
            let actual=k::cs_split_unit_number(input.as_bytes()).unwrap();
            let parts=lex_raw::split_unit_number(&input);
            assert_eq!(parts, (actual.status!=u32::MAX).then(|| (&input[..actual.value as usize],gt::KNOWN_UNITS[actual.status as usize])));
        }
    }
    println!("8 ordered tables, 102 split queries matched");
}

fn main(){
    units();
    tables();
    let data=std::fs::read("cases.bin").unwrap();
    let mut bytes=data.as_slice();
    let mut count=0;
    while !bytes.is_empty(){
        let mut h=[0;8];
        for w in &mut h {
            *w=u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
            bytes=&bytes[4..];
        }
        let [len,line,col,sid,n,t,e,b]=h;
        let s=&bytes[..len];
        let raw_end=len+n*20;
        let expected=&bytes[len..raw_end];
        let end=raw_end+t*40+e*28+b;
        let mut raw=vec![0xa5a5a5a5;5*n+1];
        let mut stack=vec![0;len+1];
        let r=k::cs_scan_raw(s,&mut raw,&mut stack).unwrap();
        assert_eq!((r.status,r.count as usize,r.progress as usize,r.remaining),(0,n,len,0));
        assert_eq!(r.lines as usize,std::str::from_utf8(s).unwrap().lines().count());
        assert_eq!(raw[5*n],0xa5a5a5a5);
        for (i,w) in expected.chunks_exact(4).enumerate() {
            assert_eq!(raw[i],u32::from_le_bytes(w.try_into().unwrap()),"vector {count} word {i}");
        }
        let _=(line,col,sid);
        count+=1;
        bytes=&bytes[end..];
    }
    println!("{count} native vectors matched");
}
