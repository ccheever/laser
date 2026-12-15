fn file_cases(){
    let path=std::path::Path::new("app.forma");
    for fail in 0..=8{
        for regular in [true,false]{
            for now in ["old","external"]{
                for after in ["new","old"]{
                    mock::start(fail,regular,now);
                    let result=write_file(path,"old",after);
                    let mut expected=mock::trace();expected.push(0);
                    expected.extend(result.err().unwrap_or_default().as_bytes());
                    row(3,&[fail,regular as u8,(now=="old") as u8,(after=="old") as u8],&[],&expected);
                }
            }
        }
    }
    for a in ["","a","😀","a\nb\n","a\r\nb\n","a\nb\nc\n","a\nc\n","a\n\n","\n","a\nb\nc","a\nb\nc\rd"]{
        for b in ["","a","b\n","a\nc\n","a\nb\nc\n","a\nb\nc","a\n\n","b","a\nb\n"]{diff_case(a,b)}
    }
    for v in ["","---","-","++\n+++\n+\r\n\n--\r\n---\n-\r","a\nb\n","\n+++\r\n-\r\n+x\r\n--a\r---\n"]{
        changed_case(v)
    }
    for text in ["","abc","A'\\\"\0\n\r\t\u{1}\u{7f}\u{fffd}\u{300}\u{2028}\u{e0000}\u{10ffff}","u\u{301}\u{a0}☺"]{
        for error in [FileError::File(text.to_owned()),FileError::Host(text.to_owned()),
            FileError::Design(vec![]),FileError::Design(vec![Diagnostic::new("x",text,0,0),Diagnostic::new("id","text",1,u32::MAX)])]{error_case(error)}
    }
    let original="forma notes\r\n\r\ntheme\r\n  note.ink = #1d4ed8  scheme=fixed // kept\r\n";
    let v=Vocab::default();
    for value in ["#b91c1c","#1d4ed8","invalid-colour"]{
        for accept in [true,false]{
            mock::start(0,true,original);
            let mut reached=false;
            let r=set_token_file_with(path,"note.ink",value,&v,&params::NONE,|before,edit|{
                reached=true;
                assert_eq!(before,original);
                diff_case(before,&edit.edited.text);
                changed_case(&edit.diff);
                if accept{Ok(())}else{Err("the app refused the candidate".to_owned())}
            });
            let mut steps=vec![1,2,3,4,5];
            if reached{if value!="#1d4ed8"{steps.push(6)}steps.push(7)}
            steps.push(match &r{Ok(_)=>0,Err(FileError::Design(_))=>11,Err(FileError::Host(_))=>12,_=>unreachable!()});
            row(7,&[if r.is_err(){steps[steps.len()-2]}else{0},(value=="#1d4ed8") as u8,0],&[],&steps);
            if let Err(e)=r{error_case(e)}
        }
    }
    let d="forma example\n\ndials\n  secondary-label: color = #111111\n\ntheme\n  -exact-secondary-label = #222222 scheme=fixed\n";
    let v=Vocab{roles:vec![Role{name:"secondary-label".into(),system:false,fallback:["#111111".into(),"#eeeeee".into()],accent:false}],..Default::default()};
    mock::start(0,true,d);
    let e=set_token_file_with(path,"secondary-label","#335577",&v,&params::NONE,|_,_|->Result<(),String>{panic!()}).unwrap_err();
    error_case(e);
    mock::start(6,true,d);
    let e=set_token_file_with(path,"x","y",&v,&params::NONE,|_,_|->Result<(),String>{panic!()}).unwrap_err();
    if let FileError::File(s)=&e{row(8,b"I/O error",&[],s.as_bytes())}
    error_case(e);
    for step in 1..=5{
        let mut trace=(1..=step).collect::<Vec<_>>();trace.push(if step==1{10}else{11});
        row(7,&[step,0,0],&[],&trace)
    }
    for (failure,steps) in [(0,&[8,9,0][..]),(8,&[8,12][..]),(9,&[8,9,12][..])]{row(7,&[failure,0,8],&[],steps)}
}
fn error_case(e:FileError<String>){
    let mut b=vec![];
    let tag=match &e{
        FileError::File(s)=>{b.extend(s.as_bytes());10},
        FileError::Host(s)=>{b.extend(s.as_bytes());12},
        FileError::Design(all)=>{
            for d in all{u(&mut b,d.line);u(&mut b,d.col);string(&mut b,d.id);string(&mut b,&d.message)}11
        }
    };
    row(4,&b,&[tag],format!("{e:?}").as_bytes())
}
fn changed_case(diff:&str){
    let edit=FileEdit{edited:Edited{text:String::new(),inverse:vec![]},diff:diff.into()};
    let mut b=vec![];for x in edit.changed_lines(){string(&mut b,&x)}
    row(5,diff.as_bytes(),&[],&b)
}
fn diff_case(a:&str,b:&str){
    row(6,a.as_bytes(),b.as_bytes(),session::file_diff("app.forma",a,b).as_bytes())
}
