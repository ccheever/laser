fn branches(){
    for s in ["","light-dark()","light-dark(,)","light-dark(a,b)","  light-dark( a , b ) ","light-dark(x(1, 2), 😀 )","light-dark(a),b)","light-dark(, b","LIGHT-DARK(a,b)","light-dark(x(1, 2), f(3, 4))","\u{2002}blue\t"]{
        for dial in [false,true]{
            let mut out=vec![];
            if let Some([a,b])=if dial{Some(crate::export_dials::sides(s))}else{crate::export::sides_of(s)}{
                field(&mut out,a.as_bytes());field(&mut out,b.as_bytes())
            }
            record(4,s.as_bytes(),&[dial as u8],&out)
        }
    }
    for src in ["forma t\n\naxes\n  x = a | b\n  y = c | d\n\ntheme\n  token = #fff\n    when x=b: #aaa\n    when x=b y=d: #333\n","forma t\n\ntheme\n  x = #fff\n","forma t\n\naxes\n  x = a | b\n  y = c | d\n\ntheme\n  token = #fff\n    when x=b y=d: #333\n    when x=b: #aaa\n"]{
        let f=crate::check(src,&crate::Vocab::default()).unwrap();
        let packet=crate::export::projection::axis_packet(&f);
        for c in crate::export::contexts(&f){
            let mut out=vec![];
            field(&mut out,c.name.as_bytes());
            for (a,b) in &c.modes{field(&mut out,a.as_bytes());field(&mut out,b.as_bytes())}
            record(5,&packet,&[c.tuple as u8,c.dark as u8],&out);
            record(5,&packet,&[c.tuple as u8,2],crate::export_dials::label(&f,c.tuple).as_bytes());
            let t=&f.design.tokens[0];
            for under in [&[][..],&["x"][..],&["y"][..]]{
                let packet=crate::export::projection::branch_packet(t,under,&c.modes);
                let r=crate::export::branch(t,under,&c.modes,c.dark).map_or(0,|i|i as u32+1);
                record(6,&packet,&[c.dark as u8],&r.to_le_bytes())
            }
        }
    }
}

fn narrow(){
    use crate::{Op,export as e};
    use serde_json::json;
    let src="forma t\n\naxes\n  x = a | b\n  y = c | d\n\ntheme\n  t = #fff\n    when x=b: #aaa\n";
    let f=crate::check(src,&crate::Vocab::default()).unwrap();
    for f in [f,crate::check(src.split("    when").next().unwrap(),&crate::Vocab::default()).unwrap()]{
    let t=&f.design.tokens[0];
    let queued=Op::SetToken{name:"t".into(),when:vec![("y".into(),"c".into())],value:"red".into(),at:None,comment:None};
    for (i,light,extra,limit) in [(0,true,false,0),(0,false,false,8),(0,false,false,1000),(2,false,false,1000),(0,true,false,1000),(1,false,false,1000),(2,true,true,1000),(3,false,true,1000)]{
        for targets in [["v","v","x","x"],["a","b","c","d"],["a","a","a","a"],["a","b","a","b"]]{
            let tuples=e::contexts(&f).chunks(2).zip(targets).map(|(cs,w)|(cs[0].modes.clone(),[w.to_string(),"dark".into()])).collect::<Vec<_>>();
            let ops=if extra{vec![queued.clone()]}else{vec![]};
            let (result,used)=crate::budget::measured(limit,||e::sample_narrow(t,&tuples,i,&["y"],&ops,light));
            let queue=ops.iter().filter_map(|op|match op{Op::SetToken{when,..}=>Some(when),_=>None}).collect::<Vec<_>>();
            let rows=tuples.iter().map(|(m,s)|json!([m,light,s[0],s[1]])).collect::<Vec<_>>();
            let mut raw=vec![0;4];json_wire(&json!([["y"],t.whens.iter().map(|w|&w.conds).collect::<Vec<_>>(),queue,rows]),&mut raw);
            let mut arg=vec![];word(&mut arg,i);word(&mut arg,limit as usize);
            let mut answer=vec![];word(&mut answer,used as usize);
            for pair in result.unwrap_or_default(){word(&mut answer,tuples[i].0.iter().position(|p|p==&pair).unwrap())}
            record(33,&raw,&arg,&answer)
        }
    }
    }
}

fn propose(){
    let src="forma t\n\naxes\n  brand = x | y\n  dark-style = a | b  under scheme=dark\n\ntheme\n  t = light-dark(#fff, #000)\n    when dark-style=b: light-dark(#fff, #222)\n";
    let f=crate::check(src,&crate::Vocab::default()).unwrap();
    let tuples=crate::export::contexts(&f).chunks(2).enumerate().map(|(i,cs)|(cs[0].modes.clone(),[(2*i).to_string(),(2*i+1).to_string()])).collect::<Vec<_>>();
    for mask in [0,1,2,3,4,8,12,15,17,34,51,68,85,119,136,170,204,255]{
        for mode in 0..3{
            let values=(0..8).map(|i|if mask&(1<<i)==0{None}else{Some(match mode{0=>"red",1=>["green","blue","green",""][i%4],_=>["red","blue"][i/4]})}).collect::<Vec<_>>();
            let (doc,out)=crate::export::sample_proposals(&f.design.tokens[0],&tuples,vec!["dark-style"],&values);
            let mut raw=vec![0;4];json_wire(&doc,&mut raw);record(35,&raw,&[],&out)
        }
    }
}
