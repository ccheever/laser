use contract_syntax::{Expr,Span,TemplatePart};
include!("local_image.rs");
include!("image_adapter.rs");
mod k { include!("abi/images.rs"); }

fn main(){
    let span=Span::default();
    let examples=["","/","..","...","x","../","x..","../x","x/../y","a//..","a/../","a/.","a/.../","a/..b/",
        "a//b","a:b","\\a","/assets/","app:","app:/","app://","app:/x","app:/../","app://x","app:/cache/",
        "app:/widgets/train.png","assets/train.png","app:/widgets/","symbol:","symbol:sf/","symbol:sf/train",
        "symbol:../","symbol:foo/../","symbol:\\","symbol","http://example.com/a.png","https://example.com/a.png","//example.com/a.png","🚆/","路"];
    let string=|s:&str|Expr::Str(s.to_owned(),span);
    let dynamic=||Expr::Ident("title".into(),span);
    let hole=||TemplatePart::Expr(dynamic());
    let text=|s:&str|TemplatePart::Text(s.to_owned());
    let choice=|a,b|Expr::Ternary(Box::new(dynamic()),Box::new(a),Box::new(b),span);
    let mut cases=vec![dynamic(),Expr::Template(vec![],span),Expr::Template(vec![hole()],span),
        Expr::Template(vec![text("a/"),hole(),text("..")],span),
        Expr::Template(vec![text("a/"),hole(),text("x:y")],span),
        Expr::Template(vec![text("a/"),hole(),text("\\")],span),
        choice(string("a"),choice(string("b"),string("/"))),
        choice(string("/"),string("a")),choice(string("a"),string("b"))];
    for path in examples {
        cases.push(string(path));
        cases.push(Expr::Template(vec![text(path),hole(),text(".png")],span));
    }
    let sweep=std::env::args().nth(1).is_some();
    let mut seed=1289u64;
    let mut seen=0;
    for i in 0..if sweep {1_000_000} else {cases.len()} {
        let mut e=cases[i%cases.len()].clone();
        if sweep {
            seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let mut s=String::new();
            for j in 0..1+(seed%6) {
                let p=(seed.rotate_left((j*9) as u32) as usize)%examples.len();
                s+=examples[p];
            }
            let alt=if seed&2!=0 {string(&s)}else{Expr::Template(vec![text(&s),hole(),text(examples[i%examples.len()])],span)};
            e=if seed&1==0 {choice(e,alt)} else {alt};
        }
        let mut events=vec![];
        image_events(&e,&mut events);
        let want=local_image(&e);
        if sweep {
            assert_eq!(k::cli_snapshot_local_image(&events).unwrap(),want,"{i}: {e:?}");
        } else {
            println!("{}\t{want}",events.iter().map(|b|format!("{b:02x}")).collect::<String>());
        }
        seen+=1;
    }
    if sweep {println!("{seen}");}
}
