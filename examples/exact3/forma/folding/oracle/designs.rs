fn publication(f:&Folding,v:&Vocab){
    let mut b=vec![];
    for pair in &f.fallbacks{
        u(&mut b,pair.is_some() as u32);
        if let Some(pair)=pair{pairs(&mut b,pair)}
    }
    b.extend(pack::errors(&f.warnings));
    row(8,&pack::checked(&f.design,v,&f.tokens,f.tuples),&[],&b);
    row(9,&pack::ir(f),&[],f.ir().as_bytes());
}
fn white(ts:&[Checked],name:&str){
    let answer=white_over(ts,name).map_or(0,|(r,d)|r.to_bits()|((d as u64)<<63));
    row(10,&pack::white(ts),name.as_bytes(),&answer.to_le_bytes())
}
fn project(f:&Folding){
    let first=&f.tokens[0].name;
    for (name,tuple) in [(first.as_str(),0),(first,f.tuples-1),(first,f.tuples),("missing",0),(first,usize::MAX)]{
        let expected=f.value(name,tuple).map_or(u32::MAX,|v|f.tokens.iter().position(|t|t.values.iter().any(|w|std::ptr::eq(v,w))).unwrap() as u32);
        let mut x=(tuple as u64).to_le_bytes().to_vec();x.extend(name.as_bytes());
        row(11,&pack::lookup(&f.tokens),&x,&expected.to_le_bytes());
    }
    for modes in [vec![],vec![("density","comfortable")],vec![("density","compact"),("dark-style","dim")],vec![("density","default"),("density","wrong")],vec![("density","none")],vec![("other","none")]]{
        let result=f.tuple(&modes).map_or(0,|v|v as u64+1);
        row(12,&pack::modes(&f.design,&modes),&[],&result.to_le_bytes())
    }
}
fn combine(d:&Design,v:&Vocab){
    let mut d=d.clone();
    let expected=check_design(d.clone(),v).err().unwrap_or_default();
    icon::aliased(&mut d.icons);
    let (_,ie)=icon::check(&d.icons,&d.tokens);
    let s=pack::design(&d,v);let mut b=vec![];
    for (i,t) in d.tokens.iter_mut().enumerate(){
        if icon::misplaced(t){
            t.kind=None;t.value.value="transparent".into();t.whens.clear();
            u(&mut b,i as u32);string(&mut b,&t.value.value)
        }
    }
    row(13,&s,&[],&b);
    let (es,ks)=match check::check(&d,v){
        Ok((ts,_,_))=>(vec![],kinds(&ts)),
        Err(e)=>e,
    };
    let mut x=vec![];u(&mut x,ks.len() as u32);
    for k in ks{u(&mut x,k as u32)}
    let e=pack::errors(&es);u(&mut x,e.len() as u32);x.extend(e);x.extend(pack::errors(&ie));
    row(14,&s,&x,&pack::errors(&expected));
    if es.is_empty() && ie.is_empty() && d.icons.is_empty(){
        let mut long=vec![Kind::Color;d.tokens.len()+1];
        long.push(Kind::Number);
        let mut x=vec![];u(&mut x,long.len() as u32);
        for &k in &long{u(&mut x,k as u32)}
        u(&mut x,0);
        row(14,&s,&x,&pack::errors(&misnamed(&d,long,v)));
    }
}

fn design_cases(){
    let v=schema();
    let packet=pack::design(&Design::default(),&v);
    let one=Folded::One(half("red"));
    let two=Folded::Pair(half("#000"),half("#fff"));
    let host=Folded::Host(Host::Platform("platform(abc)".into(),["#fefefe".into(),"bad".into()]));
    for value in [one.clone(),two.clone(),host.clone()].into_iter().chain(["CANVAS","-Exact-X","x","Unknown","Broken"].map(|n|Folded::Host(Host::Role(n.into())))){
        let mut b=vec![];
        if let Some(pair)=fallback(&value,&v){pairs(&mut b,&pair)}
        row(7,&packet,&fold::pack_check(&value),&b);
    }
    use check::DialValue as D;
    for d in [D::Inherited(DialKind::Color),D::Color(two.clone()),D::Number(0.0),D::Number(-0.0),D::Number(1e-7),D::Number(1e21),D::Length(12.5)]{
        let (tag,b)=pack::dial(&d);row(15+tag,&b,&[],ir::dial_text(&d).as_bytes())
    }
    for file in ["axes","icons","dials-influence","motion","measures","mix"]{
        let src=std::fs::read_to_string(format!("{}/tests/corpus/{file}.forma",env!("CARGO_MANIFEST_DIR"))).unwrap();
        let mut f=check(&src,&v).unwrap_or_else(|e|panic!("{file}: {e:?}"));
        publication(&f,&v);
        if file=="axes"{
            project(&f);
            f.tokens[0].role=Some("ink".into());
            white(&f.tokens,"ink");white(&f.tokens,"INK");
            f.design.name=(0..=35).map(char::from).chain("雪\\\u{7f}".chars()).collect();
            f.design.dials[0].meta=vec![("group".into(),"A\nB".into()),("k".into(),"a\"b".into())];
            f.tokens[0].fixed=true;
            f.fallbacks[0]=None;
            row(9,&pack::ir(&f),&[],f.ir().as_bytes());
            f.dials.clear();
            row(9,&pack::ir(&f),&[],f.ir().as_bytes());
        }
    }
    let empty=Folding{design:Design::default(),tokens:vec![],icons:vec![],tuples:1,warnings:vec![],fallbacks:vec![],dials:vec![]};
    publication(&empty,&v);
    for src in [
        "theme\n  ground = #ffffff\n  ink.near = #737874  pair=ground\n  ink.over = #767676  pair=ground\n",
        "theme\n  bg = #fff\n  fg = #fafafa  pair=bg\n",
        "theme\n  ink.faint = #eeeeee  pair=Canvas\n",
        "theme\n  ink = #ffffff  pair=Canvas\n  type.fixed = 14px/18px system-ui\n  type.body = -exact-body/1.35\n  type.rem = 1.25rem\n",
        "axes\n  dark-style = black | dim  under scheme=dark\n\ntheme\n  surface.page = light-dark(#ffffff, #000000)\n    when dark-style=dim: light-dark(#ffffff, #15202b)\n  text.muted = light-dark(#595959, #3a3a3a)  pair=surface.page\n",
        "axes\n  a = x | y\n  b = q | r\n\ntheme\n  bg = #fff\n  ink = #000  pair=bg\n    when a=y b=r: #fff\n",
    ]{
        let f=check(&format!("forma t\n\n{src}"),&v).unwrap();
        publication(&f,&v)
    }
    let mut f=check("forma t\n\ntheme\n  ink = #fff\n  bg = #000\n",&v).unwrap();
    for t in &mut f.tokens{t.role=Some("Name".into())}
    white(&f.tokens,"Name");
    f.tokens[0].values=vec![Value::Color(host.clone()),Value::Number(3.),Value::Color(two),Value::Color(one),Value::Color(Folded::One(half("#fff")))];
    white(&f.tokens,"Name");
    f.tokens[0].values.truncate(2);white(&f.tokens,"Name");
    f.tokens[0].values.clear();white(&f.tokens,"Name");
    f.tokens[0].pairs=vec!["bg".into()];f.fallbacks[0]=None;
    publication(&f,&v);
    f.tokens[0].values=vec![Value::Color(host.clone())];f.tokens[1].values=vec![Value::Color(host)];
    f.fallbacks=f.tokens.iter().map(|t|fallback(t.values[0].color().unwrap(),&v)).collect();
    f.warnings=contrast(&f.design,&f.tokens,1,&v);publication(&f,&v);
    // A non-default first axis and a default second axis. Keep the
    // original spelling when multiple tuples reach the same minimum.
    let multi=check("forma t\n\naxes\n  a = x | y\n  b = q | r\n\ntheme\n  bg = #fff\n  ink = #000  pair=bg\n    when a=y: #f3f3f3\n",&v).unwrap();
    publication(&multi,&v);
    for (a,b) in [
        (Folded::One(half("#fff")),Folded::Host(Host::Role("Canvas".into()))),
        (Folded::Host(Host::Role("Canvas".into())),Folded::One(half("#fff"))),
        (Folded::Host(Host::Platform("p".into(),["#ffffffffaaaa".into(),"#efefef".into()])),Folded::One(half("#fff"))),
        (Folded::Host(Host::Role("missing".into())),Folded::One(half("#fff"))),
        (Folded::One(half("#fff")),Folded::One(half("#000000fe"))),
    ]{
        f.tokens[0].values=vec![Value::Color(a)];f.tokens[1].values=vec![Value::Color(b)];
        f.fallbacks=f.tokens.iter().map(|t|fallback(t.values[0].color().unwrap(),&v)).collect();
        f.warnings=contrast(&f.design,&f.tokens,1,&v);
        publication(&f,&v);
    }
    let mut extra=f.tokens[1].clone();extra.pairs=vec!["Canvas".into()];extra.values=vec![Value::Color(Folded::One(half("#fff")))];
    f.tokens.push(extra);f.fallbacks.push(Some(["#ffffffff".into(),"#ffffffff".into()]));
    f.warnings=contrast(&f.design,&f.tokens,1,&v);
    publication(&f,&v);
    let mut longer=check("forma t\n\ntheme\n  a = #fff\n  type.fixed = 14px/1.4 serif\n",&v).unwrap();
    longer.design.tokens.truncate(1);
    longer.warnings=type_fixed(&longer.design,&longer.tokens);
    publication(&longer,&v);
    let mut v=Vocab::default();v.bases=vec!["a".into(),"b".into(),"icon.a".into()];
    for src in [
        "theme\n  a = 12px\n  c = #fff\n",
        "theme\n  a = red\n  b = 1\n",
        "theme\n  a = red\n\nicons\n  icon.a = icon(sf \"star\")\n",
        "theme\n  a = unknown\n  b = bad\n\nicons\n  icon.a = missing\n  icon.b = missing\n",
        "theme\n  a = icon(\n",
        "theme\n  a = icon(a)\n  b: icon = other\n  c = icon\n",
        "theme\n  a = red\n  a = blue\n  a = red\n  a = red\n  a = red\n",
    ]{
        let mut d=parse(&format!("forma t\n\n{src}")).unwrap();
        combine(&d,&v);
        for t in d.tokens.iter_mut().chain(d.icons.iter_mut()){t.name.line=11;t.name.col=3;t.value.line=11;t.value.col=3}
        combine(&d,&v);
        d.tokens.reverse();if let Some(t)=d.tokens.first_mut(){t.name.line=100}
        combine(&d,&v)
    }
}
