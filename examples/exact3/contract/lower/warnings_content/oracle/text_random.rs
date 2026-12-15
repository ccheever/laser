// Compare the public raw spelling boundaries with the original private
// helpers. The tree conversion is the same one the Cargo adapter uses.
mod tree;
mod sound {
    include!("pieces.rs");
    pub fn compare(s:&str,path:&str,index:usize){
        let mut pieces=vec![];
        for (i,part) in s.split('*').enumerate(){
            if i!=0{pieces.push(Piece::Hole);}
            if !part.is_empty(){pieces.push(Piece::Text(part.to_owned()));}
        }
        let mask:Vec<_>=s.bytes().map(|b|if b==b'*'{255}else{b}).collect();
        let actual=super::api::cl_warnings_sound_fits(&mask,path.as_bytes()).unwrap();
        assert_eq!(actual,fits(&pieces,path),"sound {index} {s:?} {path:?}");
    }
}
mod names {
    use contract_syntax::{Expr,TemplatePart,inline::calls::shown};
    include!("names.rs");
}
include!("applied.rs");

fn generated_text(){
    use contract_syntax::{Span,TemplatePart as P};
    let mut state=813u32;
    let mut choose=|n:usize|{
        state=state.wrapping_mul(1664525).wrapping_add(1013904223);
        ((state as u64*n as u64)>>32) as usize
    };
    let span=Span::at(1,1,1,1);
    let expr=|s:&str|{
        if !s.contains('*'){return Expr::Str(s.to_owned(),span)}
        let mut parts=vec![];
        for (i,part) in s.split('*').enumerate(){
            if i!=0{parts.push(P::Expr(Expr::Ident("x".into(),span)));}
            parts.push(P::Text(part.to_owned()));
        }
        Expr::Template(parts,span)
    };
    let chars=["a","b","a","*","**","é","\n","\0","😀","/","?"," ","\t","a*","中","a"];
    let roles=exact_kernel_style::ARIA_ROLES;
    let table=include_str!("aria").as_bytes();
    let mut tested=0;
    for i in 0..1_000_000{
        let mut word=|| (0..choose(12)).map(|_|chars[choose(chars.len())]).collect::<String>();
        let mut a=word();
        let mut b=word();
        if a.is_empty(){a.push('*');}
        if i%5==0{b=a.replace('*',"");}
        if i==0{a="x".repeat(65_536);b=a.clone();}
        sound::compare(&a,&b,i);
        let x=expr(&a);
        let y=expr(&b);
        let expected=names::names_may_match(&x,&y);
        let got=api::cl_warnings_names_may_match(&tree::Tree::pair(&x,&y).data).unwrap();
        assert_eq!(got,u32::from(expected),"names {i} {a:?} {b:?}");
        let token=roles[choose(roles.len())];
        let space=[""," ","\t","\r","\n","\u{c}","\u{b}","\u{a0}"][choose(8)];
        let raw=match i%4{
            0=>format!("{a}{space}{}{space}{b}",token.to_ascii_uppercase()),
            1=>format!("{a}{space}{token} button"),
            2=>format!("{token}{space}{b}"),
            _=>b,
        };
        let packed=api::cl_warnings_applied(raw.as_bytes()).unwrap();
        let lo=(packed>>32) as usize;
        let answer=(packed!=0).then(||std::str::from_utf8(&table[lo..lo+(packed as u32 as usize)]).unwrap());
        assert_eq!(answer,applied(&raw),"applied {i} {raw:?}");
        tested+=1;
    }
    println!("text {tested}");
}
