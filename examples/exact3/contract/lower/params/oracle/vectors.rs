use contract_lower::params;
fn hex(s: &str) -> String {
    s.bytes().map(|b| format!("{b:02x}")).collect()
}
fn names(id:&str, p:&str) {
    println!("names\t{}\t{}\t{}\t{}", hex(id),hex(p),hex(&params::token_name(id,p)),hex(&params::full_name(id,p)));
}
fn main() {
    indices();
    word::run();
    vars::run();
    timing::run();
    for id in ["post.contract#PostButton","screens/post.contract#PostButton","App","","#","a#b#c","a#","é#🦀"] {
        names(id,"radius");
    }
    names("","");
    let mut seed=1245u32;
    for _ in 0..24 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        names(&format!("f{seed}.contract#C"),&format!("n{}",seed%11));
    }
}
fn pairs(rows:&[(&str,&str)]) -> String {
    let mut blob=Vec::new();
    for (a,b) in rows {
        blob.extend((a.len() as u32).to_le_bytes());
        blob.extend((b.len() as u32).to_le_bytes());
        blob.extend(a.as_bytes());
        blob.extend(b.as_bytes());
    }
    blob.iter().map(|b|format!("{b:02x}")).collect()
}
fn flags(x:u32)->((bool,bool),Option<char>) {
    ((x&1!=0,x&2!=0),if x<256 {None} else {char::from_u32(x>>8)})
}
mod word {
    use super::{flags,hex};
    include!("word.rs");
    pub fn run() {
        let run=|s:&str,x:u32| {
            let (g,q)=flags(x);
            let (v,q)=found(s,g,q);
            let mut rows=vec![q.unwrap_or_default() as u32];
            for (a,b,_) in v {rows.extend([a as u32,b as u32]);}
            let raw:String=rows.iter().flat_map(|x|x.to_le_bytes()).map(|b|format!("{b:02x}")).collect();
            println!("found\t{}\t{x}\t{raw}",hex(s));
        };
        for s in INPUTS { run(s,0); }
        let data=super::pairs(&[("fill","T")]);
        for s in ["a param.fill b param.nope","param.fill param.fill","é param.fill param.x, param.y","'param.fill'",""] {
            let mut bad=vec![];
            let result=written(s,PLAIN,&|n|(n=="fill").then(||"T".into()),&mut bad);
            println!("rewrite\t{}\t{data}\t{}\t{}",hex(s),hex(&result),hex(&bad.join("|")));
        }
        for (s,x) in [("param.fill",1),("x param.fill",2),("param.fill\", x",34*256+1),("\"${",2),("param.fAA9911ff.C.x",0),("param.",0),("éparam.x #param.y",0),("'a\\'param.x' param.z",0),("param.f123abcde.a.",0),("param.f123abcde.A.b",0)] {run(s,x);}
    }
}
mod timing {
    use super::{hex,pairs,flags};
    include!("timing.rs");
    pub fn run() {
        let pairs_in=[("duration.fast","150ms"),("easing.standard","cubic-bezier(0.2, 0, 0, 1)"),("fast","10ms"),("duration.fast","ignored")];
        let tokens:Vec<_>=pairs_in.iter().map(|&(a,b)|(a.to_owned(),b.to_owned())).collect();
        let data=pairs(&pairs_in);
        let run=|s:&str,x:u32| {
            let (g,mut q)=flags(x);
            let (value,used)=text(s,&tokens,g,&mut q).unwrap_or_default();
            let offsets:Vec<_>=used.iter().map(|name|{
                let mut off=0;
                for (n,v) in &tokens {if n==name {return off;} off+=8+n.len()+v.len();}
                unreachable!()
            }).collect();
            let raw:String=std::iter::once(q.unwrap_or_default() as u32).chain(offsets.into_iter().map(|n|n as u32)).flat_map(u32::to_le_bytes).map(|b|format!("{b:02x}")).collect();
            println!("motion\t{}\t{data}\t{x}\t{}\t{raw}",hex(s),hex(&value));
        };
        for s in INPUTS {run(s,0);}
        for (s,x) in [("duration.fast 1s",1),("opacity duration.fast",2),("' duration.fast",39*256+1),(" duration.fast ",3),("é duration.fast fast duration.fast '",0)] {run(s,x);}
        for base in ["animation","transition","other"] {
            for suffix in ["","-duration","Duration","-delay","Delay","-timing-function","TimingFunction","Time"] {
                let key=format!("{base}{suffix}");
                println!("row\t{}\t{}",hex(&key),row(&key));
            }
        }
        for key in ["-exact-exit-animation","-exact-layout-transition","-delay",""] {
            println!("row\t{}\t{}",hex(key),row(key));
        }
    }
}

mod vars {
    use super::{flags,hex,pairs};
    struct Tokens {
        parsed:bool,
        names:Vec<(&'static str,&'static str)>,
    }
    impl Tokens {
        fn declares(&self,n:&str)->bool { !self.parsed || self.names.iter().any(|(name,_)| *name==n) }
    }
    include!("vars.rs");
    pub fn run() {
        let run=|s:&str,x:u32| {
            let tokens=Tokens{parsed:x&2==0,names:vec![("ink",""),("space.row","")]};
            let ((hole,_),mut q)=flags(x);
            let mut reason=String::new();
            let mut value=String::new();
            let mut notes=String::new();
            let status=match text(s,&tokens,hole,&mut q) {
                Ok(None)=>0,
                Ok(Some((v,f)))=>{value=v; notes=f.join("|"); 1},
                Err(Why::Unnamed)=>2,
                Err(Why::Computed)=>3,
                Err(Why::Unknown(n,f))=>{reason=n;4+f as u32}
            };
            let (whole,fb)=contract_lower::var_tokens::whole_var(s).unwrap_or_default();
            println!("var\t{}\t{}\t{x}\t{status}\t{}\t{}\t{}\t{}\t{}\t{}\t{}", hex(s),pairs(&tokens.names),q.unwrap_or_default() as u32,hex(&value),hex(&reason),hex(&notes),reads_owner(s),hex(&whole),fb as u32);
        };
        for s in INPUTS { run(s,0); }
        for (s,x) in [("var(--",1),("var(",1),("var(--ink,",1),("var(--inc,red)",2),
            ("var(--inc,red)",0),("var(--ink, \"(,\")",0),("var(--ink, a) var(--ink,b)",0),
            ("var(--ink, a) var(ink) '",0),("var(--ink) 'var(--x)",39*256),
            ("var(--exact-safe-area-corners-inset-top-other, 0px)",0),
            ("\u{3000}vAr(\u{a0}--ink \t)\n",0),("var(--unknown) var(--exact-keyboard-inset-bottom)",0),("var(--ink,)",0),
            ("1px solid var(--missing)",0),("0 var(--space.row)",0),("1px solid var(--ink)",0),
            ("var(--ink, nested(1)",0),("var(--ink,var(--inc))",0),("var(--ink)é",0),("var(--)",0)] { run(s,x); }
        for prefix in ["safe-area","safe-area-corners","layout-margins","layout-margins-corners","readable-content","readable-content-corners"] {
            for edge in ["top","bottom","left","right","x"] {
                run(&format!("var(--exact-{prefix}-inset-{edge}, 0px)"),0);
            }
        }
    }
}

fn token(identity:&str,name:&str)->params::ParamToken {
    params::ParamToken {
        token:params::token_name(identity,name),
        full:params::full_name(identity,name),
        identity:identity.into(),
        param:contract_syntax::params::ComponentParam {
            name:name.into(),kind:"length".into(),default:"1px".into(),attrs:vec![],
            span:Default::default(),default_span:Default::default(),
        },
        package:None,root:None
    }
}
fn indices() {
    let ps=vec![token("a.contract#Card","gap"),token("a.contract#Card","gap2"),
        token("a.contract#Card","g"),token("b.contract#Row","gap"),token("a.contract#Card","gap")];
    let t=|i:usize|ps[i].token.clone();
    let data=pairs(&ps.iter().map(|p|(p.token.as_str(),p.full.as_str())).collect::<Vec<_>>());
    for s in [String::from("no params here"),format!("`{}` and `{}`",t(0),t(1)),
        format!("{}{}{} param. {}",t(2),t(1),t(0),t(3)),
        format!("calc({} + {}) param.x {}",t(0),t(0),t(2)),format!("param.{}",t(3)),
        format!("param.é {}🦀",t(0))] {
        println!("shown\t{}\t{data}\t{}",hex(&s),hex(&params::shown(&s,&ps)));
    }
    let mut seen=std::collections::HashMap::new();
    let (a,b)=(0..1_000_000u32).find_map(|i|{
        let file=format!("f{i}.contract#C");
        seen.insert(params::token_name(&file,"x"),file.clone()).map(|a|(a,file))
    }).unwrap();
    for ids in [vec![&a,&b],vec![&a,&a],vec![&a,&a,&b,&b,&a],vec![&b,&a],vec![]] {
        let ps:Vec<_>=ids.iter().enumerate().map(|(i,id)|{
            let mut t=token(id,"x");
            t.param.span=contract_syntax::Span::at(1+i as u32,1,2,4);
            t
        }).collect();
        let data=pairs(&ids.iter().map(|id|(id.as_str(),"")).collect::<Vec<_>>());
        let mut msg=String::new();
        let mut rows=Vec::new();
        for err in params::collisions(&ps) {
            assert_eq!(err.id,"forma-param-collision");
            let start=msg.len() as u32;
            msg.push_str(&err.message);
            rows.extend([err.span.line-1,0,start,msg.len() as u32]);
        }
        println!("collision\t{data}\t{}\t{}",hex(&msg),words(&rows));
    }
}
fn words(rows:&[u32])->String {
    rows.iter().flat_map(|v|v.to_le_bytes()).map(|b|format!("{b:02x}")).collect()
}
