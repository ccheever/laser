use contract_syntax::{fmt,parse,SyntaxError};
use std::{io::Write,collections::BTreeSet};
fn bytes(s:&str)->String{
    let v=(0..s.len()).step_by(2).map(|i|u8::from_str_radix(&s[i..i+2],16).unwrap()).collect();
    String::from_utf8(v).unwrap()
}
#[test]
fn formatted_documents(){
    let path=std::env::var("FMT_VECTORS").unwrap();
    let mut output=std::fs::File::create(std::env::var("FMT_LOANS").unwrap()).unwrap();
    let mut seen=BTreeSet::new();
    for (i,line) in std::fs::read_to_string(path).unwrap().lines().enumerate(){
        let row:Vec<_>=line.split('\t').collect();
        if !matches!(row[0],"canonical"|"format"){continue}
        let src=bytes(row[1]);
        let result=if row[0]=="canonical"{fmt::format_canonical(&src)}else{fmt::format(&src)};
        if row[2].starts_with('!'){
            let e=result.unwrap_err();
            let fields:Vec<_>=row[2][1..].split(':').collect();
            assert_eq!(e.id,fields[0]);
            assert_eq!(e.message,bytes(fields[4]));
            assert_eq!([e.span.line,e.span.col,e.span.end_col],std::array::from_fn(|j|fields[j+1].parse::<u32>().unwrap()));
            continue
        }
        let expected=bytes(row[2]);
        assert_eq!(result.unwrap(),expected,"vector {i}");
        if row[0]=="format" && seen.insert(src.clone()){
            let loan=fmt::fixture(&src,&expected);
            for n in [i,loan.len()]{output.write_all(&(n as u32).to_le_bytes()).unwrap()}
            output.write_all(&loan).unwrap();
        }
    }
}
#[test]
fn sessions(){
    let src="component A\n  view\n    text   \"x\"\n";
    assert_ne!(fmt::format(src).unwrap(),src);
    assert_ne!(fmt::format_canonical(src).unwrap(),src);
    let mut calls=Vec::new();
    let canonical=fmt::format_scoped::<SyntaxError>(src,true,|s|{calls.push(s.to_owned());Ok(())}).unwrap();
    assert_eq!(calls,[src,&canonical]);
    assert!(canonical.contains("component A:"));
    let original=fmt::format_scoped::<SyntaxError>(src,false,|_|Ok(())).unwrap();
    assert_eq!(original,"component A\n  view\n    text \"x\"\n");
    let reject=||SyntaxError{id:"caller",span:Default::default(),message:"refused".to_string()};
    assert_eq!(fmt::format_checked(src,|_|Err(reject())).unwrap_err().id,"caller");
    assert_eq!(fmt::format_scoped("!",true,|_|Err(reject())).unwrap_err().id,"caller");
    let mut seen=0;
    assert_eq!(fmt::format_scoped(src,false,|_|{seen+=1;if seen==2{Err(reject())}else{Ok(())}}).unwrap_err().id,"caller");
    assert!(!fmt::semantic_eq(parse(src).unwrap(),parse(&src.replace("\"x\"","\"y\"")).unwrap()));
    assert!(!fmt::semantic_eq(parse(src).unwrap(),parse("").unwrap()));
    let mut f=parse(src).unwrap();
    f.names.vnext_mut();
    assert!(fmt::semantic_eq(f,parse(src).unwrap()));
}
