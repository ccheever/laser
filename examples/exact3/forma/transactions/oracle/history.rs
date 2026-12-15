use history::{What,Edit,Revert};
fn opt(d:&mut Vec<u8>,s:&Option<String>){
    if let Some(v)=s{string(d,v)}else{u(d,u32::MAX)}
}
fn strings(d:&mut Vec<u8>,v:&[String]){
    u(d,v.len() as u32);for x in v{string(d,x)}
}
fn pairs(d:&mut Vec<u8>,v:&[(String,String)]){
    u(d,v.len() as u32);for (a,b) in v{string(d,a);string(d,b)}
}
fn edit_row(d:&mut Vec<u8>,e:&Edit){
    u(d,e.what as u32);string(d,&e.name);pairs(d,&e.when);opt(d,&e.before);opt(d,&e.after)
}
fn frame(d:&mut Vec<u8>,tag:u32,fill:impl FnOnce(&mut Vec<u8>)){
    let mut row=vec![];u(&mut row,tag);fill(&mut row);u(d,row.len() as u32);d.extend(row)
}
fn operation(d:&mut Vec<u8>,op:&Op){
    match op{
        Op::AddAxis{name,values,under_dark}=>frame(d,10,|d|{string(d,name);u(d,*under_dark as u32);strings(d,values)}),
        Op::AddAxisValue{axis,value,before}=>frame(d,11,|d|{string(d,axis);string(d,value);opt(d,before)}),
        Op::AddToken{name,kind,value,meta,whens,comment:None,before}=>frame(d,12,|d|{
            string(d,name);opt(d,kind);string(d,value);strings(d,meta);u(d,whens.len() as u32);
            for (when,v,c) in whens{pairs(d,when);string(d,v);assert!(c.is_none())}opt(d,before)
        }),
        Op::SetDial{name,value}=>frame(d,20,|d|{string(d,name);string(d,value)}),
        Op::SetToken{name,when,value,at:None,comment:None}=>frame(d,21,|d|{string(d,name);pairs(d,when);string(d,value)}),
        Op::UnsetTokenWhen{name,when}=>frame(d,22,|d|{string(d,name);pairs(d,when)}),
        Op::SetParam{name,when,value,respell:None}=>frame(d,23,|d|{string(d,name);pairs(d,when);string(d,value)}),
        Op::UnsetParam{name,when,respell:None}=>frame(d,24,|d|{string(d,name);pairs(d,when)}),
        Op::RemoveToken{name}=>frame(d,30,|d| string(d,name)),
        Op::RemoveAxisValue{axis,value}=>frame(d,31,|d|{string(d,axis);string(d,value)}),
        _=>panic!("{op:?}")
    }
}
pub(crate) fn edits(a:Option<&Design>,b:Option<&Design>)->Result<Vec<Edit>,String>{
    let result=history::edits(a,b);
    let mut d=vec![];
    match &result{
        Ok(v)=>{u(&mut d,1);for e in v{frame(&mut d,1,|d|edit_row(d,e))}}
        Err(e)=>{u(&mut d,0);d.extend(e.as_bytes())}
    }
    let empty=Design::default();
    row(0,&txn::versions(a.unwrap_or(&empty),b.unwrap_or(&empty),&empty),&[],&d);
    result
}
pub(crate) fn revert(a:&Design,b:&Design,c:&Design)->Revert{
    let result=history::revert(a,b,c);
    let mut d=vec![];u(&mut d,1);
    for e in &result.already{frame(&mut d,2,|d|edit_row(d,e))}
    for e in &result.conflicts{frame(&mut d,3,|d|{edit_row(d,&e.edit);opt(d,&e.now);string(d,&e.why)})}
    for op in &result.ops{operation(&mut d,op)}
    row(1,&txn::versions(a,b,c),&[],&d);
    result
}
fn history_cases(){
    for w in [What::Token,What::Param,What::Dial,What::Axis,What::Other]{
        row(2,&(w as u32).to_le_bytes(),&[],w.name().as_bytes())
    }
    let d=parse("forma x\n\naxes\n  hue = a | b | c\n\ndials\n  space: length = 5px\n\ntheme\n  ink: color = #112233  scheme=fixed\n    when hue=b: #777777\n  tail = 8px\n\nparams\n  A.b = 3px\n    when hue=a: 1px\n\nicons\n  star = star\n").unwrap();
    let empty=Design::default();
    let _=edits(Some(&d),None);let _=edits(None,Some(&d));
    let mut e=d.clone();
    e.name="y".into(); e.dials[0].value.value="  11px ".into(); e.dials[0].range=Some(("1px".into(),"13px".into()));
    e.axes[0].values=vec!["c".into(),"d".into()];
    e.tokens[0].value.value="white".into(); e.tokens[0].meta.clear();
    e.icons[0].value.value="circle".into();
    e.params[0].value.value="7px".into();e.params[0].whens.clear();
    e.exports=Some(vec![d.tokens[1].name.clone()]);
    for (a,b) in [(&empty,&d),(&d,&empty),(&d,&e),(&e,&d)]{
        let _=edits(Some(a),Some(b));
        for now in [&empty,&d,&e]{revert(a,b,now);}
    }
    for i in 0..9{
        let mut bad=d.clone();
        macro_rules! twice{($rows:expr)=>{{let x=$rows[0].clone();$rows.push(x);}}}
        match i{
            0=>twice!(bad.axes),1=>twice!(bad.dials),2=>twice!(bad.tokens),3=>twice!(bad.params),4=>twice!(bad.icons),
            5=>twice!(bad.tokens[0].whens[0].conds),6=>twice!(bad.params[0].whens[0].conds),
            7=>twice!(bad.tokens[0].whens),_=>twice!(bad.params[0].whens)
        }
        let _=edits(Some(&bad),None); let _=edits(None,Some(&bad));revert(&d,&e,&bad);
    }
}

fn axis_cases(){
    let make=|s:&str,under:bool|{
        let mut d=parse("forma t\n\naxes\n  mode = a | b\n").unwrap();
        d.axes[0].under_dark=under;d.axes[0].values=s.chars().map(|x|x.to_string()).collect();d
    };
    for (a,b,c) in [
        ("abc","abcx","abcx"),("abc","ac","ac"),("abc","ac","a"),("abc","ac","c"),
        ("aa","a","a"),("a","aa","aa"),("aab","b","ab"),("a","b","aa"),
        ("abc","ac","acb"),("abc","ac","abcx"),("ab","b","baa"),("ab","b","aab"),
        ("abc","ac","ca"),("abc","ac","axbc"),("ab","cx","bca"),("abc","axc","xyc"),
        ("a","b","aac"),("a","ab","aba"),("aaa","a","b"),("aa","ba","ba")
    ]{revert(&make(a,false),&make(b,false),&make(c,false));}
    for (a,b,c) in [(true,false,false),(true,true,false),(false,true,false)]{
        revert(&make("ab",a),&make("ac",b),&make("ac",c));
    }
}

fn declaration_cases(){
    let mut a=parse("forma t\n\naxes\n  t = a | b\n\ndials\n  x: length = 5px\n\ntheme\n  head = #abc\n    when t=a: #000\n    when t=b: #fff\n  tail = 5px\n").unwrap();
    let mut param=parse("forma t\n\nparams\n  MapCard.size = 8px\n").unwrap();
    param.params[0].meta.push(("label".into(),"Width".into()));
    revert(&param,&Design::default(),&Design::default());
    let mut b=a.clone();
    a.exports=Some(a.tokens.iter().map(|t|t.name.clone()).collect());
    a.tokens[0].meta=vec![("k".into(),"-a_b.1%#".into()),("m".into()," \"a\\b\" ".into())];
    a.tokens[0].whens[0].conds.push(("u".into(),"b".into()));
    let mut w=a.tokens[0].whens[1].clone();w.conds.clear();
    a.tokens[0].whens.push(w);
    b.tokens[0].whens[1].value.value="other".into();
    let _=edits(Some(&a),Some(&b));
    for c in [&a,&b]{revert(&a,&b,c);revert(&a,&Design::default(),c);}
    let mut c=a.clone();c.dials[0].value.value="6px".into();
    c.tokens[0].whens[1].value.value="later".into();
    revert(&a,&Design::default(),&c);
    b.dials.remove(0);
    revert(&a,&b,&c);
    a.tokens[0].whens.pop();
    let mut q=a.clone();q.tokens[0].whens.reverse();q.tokens[0].whens[0].value.value="black".into();
    revert(&a,&Design::default(),&q);
    let mut z=Design::default();z.tokens.push(a.tokens[0].clone());
    z.tokens[0].whens.push(a.tokens[0].whens[0].clone());
    z.tokens[0].whens[2].conds.pop();
    let _=edits(Some(&z),None);
    let x=parse("forma t\n\ncomponent Logo\n  params\n    size: length = 8px\n").unwrap();
    let mut x2=x.clone();x2.components[0].params[0].value.value="4px".into();
    x2.components.push(x.components[0].clone());
    let _=edits(Some(&x),Some(&x2));
    let _=edits(None,Some(&x2));
}
