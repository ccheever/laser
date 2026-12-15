fn fate_cases(){
    use import::engine::{self,Fate::*};
    let samples=[
        ("--x","red",Mapped),("--y","2px",NotColour),("--x","black",Mapped),
        ("--x","1px",NotColour),("--y","3px",NotColour),("--z","",NotColour),
        ("--y","grey",Superseded),("--x","var(--y)",NotColour),("--a","x",Aux),
        ("--b","red",Collided("--x".into())),("--c","x",Deep),
        ("--w","red",Unresolved((Some("ocean".into()),true))),("--w","4px",NotColour),
        ("--w","var(--oops)",NotColour),("--a","x",Superseded),
        ("--font-family","abc",NotColour),("--font-family","2em",NotColour),
        ("--shadow-big","3px 4px red",NotColour),("--shadow-big","2px",NotColour),
        ("--z","x",NotColour),("--i"," InItial ",NotColour),("--f","inherit",NotColour),
        ("--h","currentColor",NotColour),("--h"," oklch(60% 0 0) ",NotColour),
        ("--h","color(display-p3 0 1 0)",NotColour),("--d","x",NotColour),("--d","1em",NotColour),
        ("--z","var(--bad)",NotColour),("--b2","2px",NotColour),("--b2","blue",Mapped),
        ("--u","blue",Mapped),("--u","red",Mapped),("--u","black",Mapped),
        ("--w","red",Mapped),("--w","var(--missing)",NotColour)
    ];
    for n in 0..=samples.len(){
        let decls=samples[..n].iter().map(|(v,x,_)|(":root".into(),v.to_string(),x.to_string(),vec![])).collect::<Vec<engine::Decl>>();
        let f=samples[..n].iter().map(|(_,_,f)|f.clone()).collect::<Vec<_>>();
        for tail in [true,false]{
            let names=engine::name(&decls,|key|match key{"--b"=>Some("--x".into()),"--a"=>None,_=>Some(key.into())});
            let mut flags=vec![];
            let why=decls.iter().zip(&f).map(|((_,_,x,_),f)|{
                let ask=*f==NotColour && !x.trim().is_empty() && !(tail&&x.trim().eq_ignore_ascii_case("initial")) &&
                    engine::reference(x).is_none() && (tail||exact_color::parse(x).is_some());
                flags.push(ask as u8);
                if ask{import::unfolded(x)}else{None}
            }).collect::<Vec<_>>();
            let data=twire::fates(&decls,&names,&f,&why);
            let tags=import::shadcn::other(&decls).into_iter().map(|k|match k{
                Some("length")=>1,Some("box-shadow")=>2,Some("family")=>3,_=>0
            }).collect::<Vec<_>>();
            let (mapped,other,sources,errors)=if tail{import::tailwind::fates(decls.clone(),names,f.clone())}
                else{import::shadcn::fates(decls.clone(),names,f.clone())};
            let mut b=vec![];
            u(&mut b,mapped as u32);u(&mut b,other.len() as u32);
            for &(i,_) in &other{u(&mut b,i as u32);u(&mut b,tags[i] as u32)}
            u(&mut b,sources.len() as u32);
            for (key,src) in &sources{
                string(&mut b,key);u(&mut b,src.len() as u32);
                for item in src{record_report(&mut b,item)}
            }
            for item in &errors{record_report(&mut b,item)}
            row(if tail{24}else{23},&data,&tags,&b);
            row(if tail{26}else{25},&data,&[],&flags);
            if !tail{
                let mut result=vec![];
                for (_,key,_,_) in &decls{
                    let found=sources.iter().any(|(k,_)|k==key)||other.iter().any(|&(i,_)|decls[i].1==*key);
                    u(&mut result,if found{decls.iter().position(|d|d.1==*key).unwrap() as u32+1}else{0})
                }
                row(27,&data,&tags,&result);
            }
        }
    }
}
