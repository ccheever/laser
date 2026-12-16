// Appended only in a scratch observation build. Call the original private
// functions with the same parser and formatter as the unmodified library.
fn hex(s: &[u8]) -> String {
    use std::fmt::Write;
    let mut out=String::new();
    for b in s {write!(out,"{b:02x}").unwrap();}
    out
}

fn words(s: &[u32]) -> String {
    hex(&s.iter().flat_map(|n| n.to_le_bytes()).collect::<Vec<_>>())
}

/// Emit the private edit and paint replies for the differential replay.
pub fn observe(input: &str) {
    let mut source = input.to_string();
    let mut slate=false;
    let (_,raw)=crate::parser::parsed_with_edits(input,0);
    let (spans,text)=pack(&raw);
    let edits=retired_edits(input);
    if !edits.is_empty() {
        let mut rows=Vec::new();
        let mut sorted=Vec::new();
        for (lo,hi,s) in edits {
            rows.extend([lo as u32,hi as u32,s.len() as u32]);
            sorted.extend_from_slice(s.as_bytes());
        }
        println!("R {} {} {} {} {}",hex(input.as_bytes()),words(&spans),hex(&text),words(&rows),hex(&sorted));
    }
    let edits=loop {
        let (parsed,edits)=crate::parser::parsed_with_edits(&source,0);
        let errors=parsed.err().map(|p|p.errors).unwrap_or_default();
        let mut ids=Vec::new();
        let ends: Vec<_>=errors.iter().map(|e|{
            ids.extend_from_slice(e.id.as_bytes());
            ids.len() as u32
        }).collect();
        let rewrite=!slate && errors.iter().any(|e|is_slate_legacy(e.id));
        let kept: Vec<_>=errors.iter().enumerate().filter(|(_,e)|!is_retired(e.id)).map(|(i,_)|i as u32).collect();
        let op=if rewrite {2} else if kept.is_empty(){3} else if slate {10} else {11};
        println!("P {} {} {} {} {} {}",hex(source.as_bytes()),slate as u32,hex(&ids),words(&ends),op,if rewrite {String::new()} else {words(&kept)});
        if rewrite {
            source=crate::fmt_slate::rewrite_legacy(input);
            slate=true;
        } else if kept.is_empty() {break edits;} else {return;}
    };
    let (spans,text)=pack(&edits);
    let mut marks=Vec::new();
    let corrected=apply_edits_with(&source,edits,|x,y|marks.extend([x as u32,y as u32]));
    println!("A {} {} {} {} {}",hex(source.as_bytes()),words(&spans),hex(&text),words(&marks),hex(corrected.as_bytes()));
    let Ok(file)=crate::parse(&corrected) else {return};
    let tokens=crate::Lexer::tokenize(&corrected,1).unwrap();
    let mut d=Document::encode(&file,&tokens);
    // Record parser replies for exactly the value lookups the original made.
    REQUESTS.with(|r|r.borrow_mut().clear());
    let answer=press::rewrite(&corrected,&file);
    let requests=REQUESTS.with(|r|r.take());
    for &i in &requests {
        let p=crate::parser::attribute_value_end(&tokens,i as usize).unwrap();
        d.tokens[7*i as usize+5]=p.line;
        d.tokens[7*i as usize+6]=p.end_col;
    }
    let (status,span,value)=match answer {
        Ok(s)=>(0,Vec::new(),s),
        Err(es)=>{
            assert_eq!(es.len(),1);
            let e=&es[0];
            assert_eq!(e.id,"syntax-migrate-press");
            (2,vec![e.span.line,e.span.col,e.span.end_col,e.span.source_id],e.message.clone())
        }
    };
    println!("W {} {} {} {} {} {} {} {} {} {}",hex(corrected.as_bytes()),words(&d.owners),
        words(&d.attrs),words(&d.pos),words(&d.tokens),hex(&d.text),words(&requests),
        status,words(&span),hex(value.as_bytes()));
}
thread_local! {static REQUESTS:std::cell::RefCell<Vec<u32>>=Default::default();}
