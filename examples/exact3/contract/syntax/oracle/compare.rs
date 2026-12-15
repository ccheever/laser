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

use contract_syntax::{lex_raw, HOST_COMMANDS};
use std::io::{BufWriter, Write};
use std::path::Path;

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

fn collect(dir:&Path, sources:&mut Vec<String>) {
    let mut paths: Vec<_> = std::fs::read_dir(dir).unwrap().map(|p|p.unwrap().path()).collect();
    paths.sort();
    for path in paths {
        if path.is_symlink() { continue; }
        if path.is_dir() { collect(&path,sources); }
        else if path.extension().is_some_and(|s| s=="contract") {
            if let Ok(s)=std::fs::read_to_string(path) { sources.push(s); }
        }
    }
}

fn inputs() -> Vec<String> {
    let mut v=vec![
        "", "\r", "\r\n", "α\r\n🙂", "rows.1.0", "rows. 1.0", "1.1e-x 2E+0px 3s- 0.1.2",
        "-webkit-a= --foo == --x = -apple-b= -exact-c = a-b --y=1 #ffa",
        "\u{feff}component App\n  view\n    text \"x\"\n",
        "component App {\n  state n: number = 1\n  view {\n    column(gap=14px, width=100%, margin-top=-8px) {\n      /- text(\"off\")\n      text(\"ok\")\n    }\n  }\n}\n",
        "assert a?.b ?? 1 === 1\n", "test \"x\"\n  size 1200x800\n  tap midi \"k\" 90 3c 40\n",
        "a\x00x //🙂\r\n", "\"\\\r\n", "\"\\é\"", "button#save #fx\n", "\t\t// x\n",
    ].into_iter().map(String::from).collect::<Vec<_>>();
    v.push(gt::OPERATORS.join(" "));
    v.push("\x60a$\x7b {\"}\":\x60$\x7bx}\x60} } b\x60x".to_string());
    v.push(format!("{}{}", "\x60$\x7b".repeat(200),"}\x60".repeat(200)));
    let chunks = ["a","1","9","0","_", "px"," .","ms","\"","\\","\x60","$\x7b","}","{","[","]","(",")","//","/-","--",
        "-webkit-","-","=","==","===","!","??","\r","\t","\n","\r\n","\0","😀","é"," ","  ","#",";","e","/","component","\"text\"","+",".","?","\\u","<","!=","\u{feff}"];
    let mut seed=0xa9d11223u32;
    for _ in 0..3000 {
        let mut s=String::new();
        for _ in 0..seed%61 {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            s.push_str(chunks[(seed>>8) as usize%chunks.len()]);
        }
        seed=seed.rotate_left(11).wrapping_add(59);
        v.push(s);
    }
    let before=v.len();
    collect(&Path::new(&std::env::var("LANE_ROOT").unwrap()).join("rust"),&mut v);
    println!("{} UTF-8 repository files plus {} constructed cases",v.len()-before,before);
    v
}

fn raw(src:&str, dst:&mut impl Write) -> usize {
    let rows=lex_raw::scan_raw(src);
    let mut words=vec![0xa5a5a5a5;5*rows.len()+1];
    let mut stack=vec![0;src.len()+1];
    let res=k::cs_scan_raw(src.as_bytes(),&mut words,&mut stack).unwrap();
    assert_eq!((res.status,res.progress as usize,res.count as usize,res.lines as usize,res.remaining),(0,src.len(),rows.len(),src.lines().count(),0),"{src:?}");
    assert_eq!(words.pop(),Some(0xa5a5a5a5));
    let mut end=0;
    for (tok,got) in rows.iter().zip(words.chunks_exact(5)) {
        assert_eq!(got,[tok.kind as u32,tok.start,tok.end,tok.line,tok.col],"{src:?} {tok:?}");
        assert_eq!(end,tok.start);
        assert_eq!(&src[got[1] as usize..got[2] as usize],tok.text(src));
        assert_eq!(tok.is_trivia(),matches!(got[0],1..=3));
        end=tok.end;
    }
    assert_eq!(src.len(),end as usize);
    dst.write_all(&(src.len() as u32).to_le_bytes()).unwrap();
    dst.write_all(src.as_bytes()).unwrap();
    dst.write_all(&(rows.len() as u32).to_le_bytes()).unwrap();
    for w in words { dst.write_all(&w.to_le_bytes()).unwrap(); }
    rows.len()
}

fn main() {
    units();
    tables();
    let mut dst=BufWriter::new(std::fs::File::create("cases.bin").unwrap());
    let mut count=0;
    for src in inputs() {
        count+=raw(&src,&mut dst);
    }
    println!("{count} raw tokens matched");
}
