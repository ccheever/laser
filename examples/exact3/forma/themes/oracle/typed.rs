pub(crate) fn picked(b:&mut Vec<u8>,rows:&mut Vec<twire::Draft>,own:&[usize],kind:&str,values:&[(Option<String>,&str)],sided:bool,token:impl Fn(&str)->Option<String>){
    u(b,own.len() as u32);for &i in own{u(b,i as u32)}
    let mut why=if sided{Some(import::kinds::SIDED.to_string())}else if values.is_empty(){Some("no value".into())}else{None};
    string(b,why.as_deref().unwrap_or(""));
    let mut reply=vec![];
    if why.is_none(){
        u(b,values.len() as u32);
        for (theme,text) in values{
            let name=theme.clone().unwrap_or_default();
            string(b,&name);string(b,text);
            if why.is_none(){match import::kinds::bare(text,&token){
                Ok(v)=>reply.push((name,v)),Err(e)=>why=Some(e)
            }}
        }
    }
    rows.push((own.to_vec(),kind.to_string(),reply,why))
}

pub(crate) fn draft_rows(decls:&[import::engine::Decl],names:&import::engine::Names,themes:&[String],b:&[u8],rows:&[twire::Draft],tokens:&[import::Mapped],errors:&[import::Unmapped])->Vec<u8>{
    row(29,&xwire::declarations(decls,Some(names),&[],themes),&[],b);
    let data=twire::drafts(decls,names,rows);
    reply_packet(decls,names,b,rows,&data);
    let mut out=vec![];
    let mut accepted=tokens.iter();let mut reports=errors.iter();
    for (i,(own,_,_,why)) in rows.iter().enumerate(){
        if why.is_some(){
            u(&mut out,0);u(&mut out,own.len() as u32);
            for _ in own{record_report(&mut out,reports.next().unwrap())}
        }else{
            u(&mut out,i as u32+1);
            let t=accepted.next().unwrap();
            string(&mut out,&t.name);string(&mut out,t.kind.unwrap());string(&mut out,&t.value);
            u(&mut out,t.whens.len() as u32);
            for (conds,value) in &t.whens{
                assert_eq!(conds.len(),1);assert_eq!(conds[0].0,"theme");
                string(&mut out,&conds[0].1);string(&mut out,value)
            }
        }
    }
    assert!(accepted.next().is_none()&&reports.next().is_none());
    row(30,&data,&[],&out);
    data
}

pub(crate) fn radius_rows(prefix:&str,have:&[import::Mapped],vars:&[String],extra:&[twire::Extra],tokens:&[import::Mapped]){
    let mut b=vec![];
    assert_eq!(tokens.len(),extra.len());
    for (t,(var,written)) in tokens.iter().zip(extra){
        string(&mut b,&t.name);string(&mut b,&t.value);string(&mut b,var);string(&mut b,written)
    }
    row(31,&twire::radius(have,vars),prefix.as_bytes(),&b)
}

pub(crate) fn review_rows(data:&[u8],mapped:usize,all:&[import::Mapped],tokens:&[import::Mapped],sources:&[(String,Vec<import::Unmapped>)],reports:&[import::Unmapped]){
    let mut b=vec![];u(&mut b,mapped as u32);u(&mut b,tokens.len() as u32);
    for t in tokens{u(&mut b,all.iter().position(|x|x==t).unwrap() as u32)}
    u(&mut b,sources.len() as u32);
    for (key,src) in sources{
        string(&mut b,key);u(&mut b,src.len() as u32);
        for item in src{record_report(&mut b,item)}
    }
    for item in reports{record_report(&mut b,item)}
    row(32,data,&[],&b)
}

fn typed_cases(){
    use import::{engine,Mapped};
    let d=crate::parse("forma t\n").unwrap();
    let vocab=Vocab::default();
    let themes=vec!["ocean".to_string(),"land".to_string(),"city".to_string()];
    let axes=vec![("theme".to_owned(),vec!["default".into(),"ocean".into(),"land".into(),"city".into()])];
    for prefix in ["a",""]{
        for stage in 0..12{
            let radius=if stage==0{"--r"}else{"--radius"};
            let mut decls=vec![];let mut others=vec![];
            let mut push=|key:&str,v:&str,kind:&'static str,targets:&[usize]|{
                others.push((decls.len(),kind));
                decls.push((":root".into(),key.to_string(),v.to_string(),targets.iter().map(|&i|{
                    ((i>=2).then(||themes[i/2-1].clone()),i%2!=0)
                }).collect::<Vec<_>>()))
            };
            push(radius,match stage{2=>"1px",3=>"x",4=>"var(--side)",_=>"8px"},"length",&[0]);
            push("--side"," 2em ","length",&[0,1]);
            if stage>=4{push("--side","3em","length",&[3])}
            push("--alias","var(--side)","length",&[1]);
            push("--font-a","'a  b'","family",&[2,3]);
            push("--shadow","0 2px 3px red","box-shadow",&[0,1]);
            push("--font-b","abc","family",&[]);
            push("--font-a","var(--missing)","family",&[4]);
            push("--v","var(--side,2em)","length",&[0]);
            push("--number","5px","length",&[5]);
            push("--number","5px ","length",&[2]);
            push("--number","4px ","length",&[4]);
            if stage==5{push("--radius-sm","2px","length",&[0])}
            if stage==6{push("--radius","  8px ","length",&[1])}
            if stage==7{push("--radius"," 5px ","length",&[1])}
            if stage==8{push("--radius"," 7px ","length",&[4])}
            if stage==9{push("--radius"," 6px ","length",&[2,3,4,5])}
            if stage==10{push("--radius"," 6px ","length",&[2,3,4,5]);push("--radius","8px","length",&[4,5])}
            if stage==11{decls.clear();others.clear()}
            let names=engine::name(&decls,|key|{
                let s=import::shadcn::segments(key);
                Some(import::forma_name(prefix,&s.iter().map(String::as_str).collect::<Vec<_>>()))
            });
            let mut tokens=vec![Mapped{name:"ink".into(),kind:None,value:"#abc".into(),whens:vec![]}];
            if stage==1{tokens.push(Mapped{name:import::forma_name(prefix,&["radius","xl"]),kind:None,value:"#abc".into(),whens:vec![]})}
            import::shadcn::exercise(&names,prefix,&decls,&others,&names.names,&themes,&axes,(&d,&vocab),&mut tokens,&mut vec![],&mut vec![]);
        }
    }
    for count in 0..6{
        let mut labels=vec![];
        let mut derived=0;
        for i in 0..count{
            let name=if i%2==0{derived+=1;"(derived)"}else{":root"};
            string(&mut labels,name)
        }
        for shad in [true,false]{
            let mut x=vec![];for n in [count,2*count,count+count,shad as u32]{u(&mut x,n)}
            let mut b=vec![];u(&mut b,count);u(&mut b,if shad{count-derived}else{count});
            row(33,&labels,&x,&b);
        }
    }
}

fn reply_packet(decls:&[import::engine::Decl],names:&import::engine::Names,s:&[u8],rows:&[twire::Draft],data:&[u8]){
    let mut b=vec![];
    let base=twire::drafts(decls,names,&[]);
    u(&mut b,base.len() as u32);b.extend(base);
    let mut kinds=vec![0;decls.len()];
    let mut cursor=0;
    let mut responses=vec![];
    for (own,k,values,why) in rows{
        for i in own{kinds[*i]=match k.as_str(){"length"=>1,"box-shadow"=>2,"family"=>3,_=>panic!("{k}")}}
        let t=u32::from_le_bytes(s[cursor..cursor+4].try_into().unwrap()) as usize;
        let mut off=cursor+4+4*t;
        let msg=u32::from_le_bytes(s[off..off+4].try_into().unwrap()) as usize;
        off+=4+msg;
        if msg==0{
            let n=u32::from_le_bytes(s[off..off+4].try_into().unwrap()) as usize;
            off+=4;
            for j in 0..n{
                off+=4+u32::from_le_bytes(s[off..off+4].try_into().unwrap()) as usize;
                if let Some((_,v))=values.get(j){
                    u(&mut responses,off as u32);u(&mut responses,0);string(&mut responses,v)
                }else if j==values.len(){
                    u(&mut responses,off as u32);u(&mut responses,1);string(&mut responses,why.as_ref().unwrap())
                }
                off+=4+u32::from_le_bytes(s[off..off+4].try_into().unwrap()) as usize
            }
        }
        cursor=off
    }
    assert_eq!(cursor,s.len());
    u(&mut b,kinds.len() as u32);for k in kinds{u(&mut b,k)}
    b.extend(responses);
    row(45,s,&b,data);
}
