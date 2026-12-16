use format_ffi as k;
pub const WIDTH:usize=K_WIDTH;
pub fn format(src:&str)->Result<String,SyntaxError>{
    drive(src,k::cs_format().unwrap(),|_|Ok(()),|_|Ok(()))
}
pub fn format_canonical(src:&str)->Result<String,SyntaxError>{
    crate::fmt_slate::format_slate(src)
}
pub fn format_checked<E:From<SyntaxError>>(src:&str,check:impl FnOnce(&File)->Result<(),E>)->Result<String,E>{
    format_checked_in(src,check,true)
}
pub(crate) fn format_checked_in<E:From<SyntaxError>>(src:&str,check:impl FnOnce(&File)->Result<(),E>,normalize:bool)->Result<String,E>{
    drive(src,k::cs_format_checked(normalize).unwrap(),check,|_|Ok(()))
}
pub fn format_scoped<E:From<SyntaxError>>(src:&str,canonical:bool,check:impl FnMut(&str)->Result<(),E>)->Result<String,E>{
    drive(src,k::cs_format_scoped(canonical).unwrap(),|_|Ok(()),check)
}
pub fn semantic_eq(a:File,b:File)->bool{
    let mut w=Input::default();
    let left=a.write(&mut w);
    let right=b.write(&mut w);
    let d=w.document();
    let answer=k::cs_semantic_eq(left as u32,right as u32,&d.rows,&d.cells,&d.ranges,&d.edges,&d.bytes,&mut vec![0;d.rows.len()]).unwrap();
    assert!(answer<=1);
    answer==1
}
struct Stream { raw:Vec<u32>, tokens:Vec<u32> }
fn stream(src:&str)->Stream {
    let n=src.len()+8;
    let mut raw=vec![0;5*n];
    let mut tokens=vec![0;33*n];
    let status=k::cs_lex(src.as_bytes(),1,1,0,2,&mut raw,&mut tokens,&mut vec![0;140],&mut vec![0;4*n],&mut vec![0;2*n]).unwrap();
    assert_eq!((status.status,status.errors),(0,0));
    raw.truncate(5*status.raw_count as usize);
    tokens.truncate(11*status.count as usize);
    Stream{raw,tokens}
}
fn layout(src:&str,file:&File,s:&Stream)->String{
    let events=crate::parser::parse_cst_events(src).1.into_iter().flat_map(|e|[e.start_raw,e.end_raw,e.kind as u32,e.seq]).collect::<Vec<_>>();
    let size=events.len()/4+s.raw.len()/5+1;
    let mut nodes=vec![0;size*9];
    let c=k::cs_build_cst(src.as_bytes(),&s.raw,&events,&mut vec![0;size],&mut vec![0;size*6],&mut nodes).unwrap();
    assert_eq!(c.status,0);
    nodes.truncate(c.value as usize*9);
    let mut w=Input::default();
    let root=file.write(&mut w) as u32;
    let d=w.document();
    let mut n=(src.len()*2+32).min(u32::MAX as usize);
    loop{
        let mut dst=vec![0;n];
        let used=k::cs_fmt_layout(src.as_bytes(),&s.tokens,&s.raw,&nodes,root,&d.rows,&d.cells,&d.ranges,&d.edges,&d.bytes,
            &mut vec![0;(s.tokens.len()/11+1)*8],&mut vec![0;7*(src.len()+1)],&mut vec![0;d.rows.len()],
            &mut vec![0;root as usize+1],&mut vec![0;d.edges.len()],&mut dst).unwrap();
        if used!=u32::MAX{
            dst.truncate(used as usize);
            return String::from_utf8(dst).unwrap()
        }
        assert!(n<u32::MAX as usize);
        n=(2*n).min(u32::MAX as usize)
    }
}
fn diagnostic(op:u32)->SyntaxError{
    let mut dst=[0;192];
    let n=k::cs_fmt_diagnostic(op,&mut dst).unwrap();
    let (name,text)=std::str::from_utf8(&dst[..n as usize]).unwrap().split_once('\0').unwrap();
    SyntaxError{id:static_id(name),message:text.to_owned(),span:Span::point(1,1)}
}
pub(crate) fn drive<E:From<SyntaxError>>(src:&str,mut req:u32,check:impl FnOnce(&File)->Result<(),E>,mut scope:impl FnMut(&str)->Result<(),E>)->Result<String,E>{
    let mut check=Some(check);
    let mut input=std::borrow::Cow::Borrowed(src);
    let mut output=String::new();
    let (mut raw,mut file,mut formatted,mut final_raw)=(None,None,None,None);
    let mut before=None;
    let mut lexed=None;
    loop{
        let normalize=req&1024!=0;
        let mut accepted=true;
        match req&255 {
            0=>return Ok(output),
            1=>scope(src)?,
            2=>raw=Some(parse_source_partial_raw(src,0).map_err(|mut p|p.errors.swap_remove(0))?),
            3=>input=crate::fmt_slate::rewrite_legacy(src).into(),
            4=>input=crate::parser::shorten_optional_types(input.into_owned()).into(),
            5=>{
                let t=Lexer::tokenize(&input,1).map_err(SyntaxError::from)?;
                file=Some(crate::parser::parse_tokens(&input,t,normalize)?.0);
            }
            6=>check.take().unwrap()(file.as_ref().unwrap())?,
            7=>{
                let tokens=stream(&input);
                output=layout(&input,file.as_ref().unwrap(),&tokens);
                before=Some(tokens);
            }
            8=>{
                lexed=Some(Lexer::tokenize(&output,1).map_err(SyntaxError::from)?);
                let first=before.as_ref().unwrap();
                let after=stream(&output);
                accepted=k::cs_fmt_same_tokens(input.as_bytes(),&first.raw,&first.tokens,output.as_bytes(),&after.raw,&after.tokens).unwrap();
            }
            9=>formatted=Some(crate::parser::parse_tokens(&output,lexed.take().unwrap(),normalize)?.0),
            10=>accepted=semantic_eq(file.take().unwrap(),formatted.take().unwrap()),
            11=>final_raw=Some(parse_source_partial_raw(&output,0).map_err(|mut p|p.errors.swap_remove(0))?),
            12=>accepted=semantic_eq(raw.take().unwrap(),final_raw.take().unwrap()),
            13=>scope(&output)?,
            20..=22=>return Err(diagnostic(req).into()),
            _=>unreachable!()
        }
        req=k::cs_fmt_resume(req,accepted).unwrap()
    }
}
