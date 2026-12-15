mod k {
    include!(env!("BINDINGS"));
}
include!(env!("PRIVATE_SCRIPT"));
use std::hint::black_box;
use std::time::Instant;

fn render(s:&str, shape:&str, mode:u32) -> String {
    let kind=[HistoryMode::Document,HistoryMode::Memory,HistoryMode::Hash][mode as usize];
    sanitize_embed_body(unwrap_script(s),shape,kind)
}

fn batch(s:&str, laser:bool) -> (usize,u128) {
    let mut total=0;
    let now=Instant::now();
    for _ in 0..1000 {
        let x=black_box(s);
        let y=if laser {
            let mut d=vec![0;x.len()];
            let n=k::web_publication_script(x.as_bytes(),b"",1,&mut d).unwrap();
            d.truncate(n.try_into().unwrap());
            String::from_utf8(d).unwrap()
        } else {render(x,"",1)};
        total+=black_box(y).len();
    }
    (total,now.elapsed().as_nanos())
}
fn main() {
    if std::env::args().nth(1).is_some() {
        let s="<script>(()=>{document.activeElement;window.scrollTo(0);})();</script>";
        for i in 0..11 {
            let (a,b)=if i%2==0 {(batch(s,false),batch(s,true))} else {
                let b=batch(s,true);
                (batch(s,false),b)
            };
            let c=batch(s,false);
            assert_eq!(a.0,b.0);
            assert_eq!(a.0,c.0);
            println!("{} {} {} {}",a.0,a.1,b.1,c.1);
        }
        return;
    }
    let mut seed=1212002u32;
    let mut next=|n:usize| {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed>>8) as usize%n
    };
    let words=["", "x","\n","\0","é","😀","\u{3000}","</script>","<!--","</style","</StyLe>","r.addEventListener('","document.body","document.currentScript","document.activeElement","window.scrollTo(","scrollTo(","new ResizeObserver(","function documentHead(){","else m?.remove();}",">","<script>","})();</script>","document.title=","const shapeData=document.currentScript.previousElementSibling,shapeSites=JSON.parse(shapeData.textContent);shapeData.remove();"];
    let mut tmp=[0u8;4096];
    let mut count=0;
    for i in 0..1_000_000 {
        let mut s=String::new();
        for _ in 0..next(5) { s.push_str(words[next(words.len())]); }
        s.push(char::from(next(256) as u8));
        if i%128==0 {
            s.push_str(&"x".repeat(245+(i/128)%17));
            s.push_str("docuconst r=document.currentScript.parentElement;ment.activeElement");
            s.push_str("window.scrollTo(1);new ResizeObserver(");
        }
        let shape=if i%3==0 {format!("<s>{}</script>",words[next(words.len())])} else {words[next(words.len())].into()};
        let mode=next(3) as u32;
        let want=render(&s,&shape,mode);
        let n=k::web_publication_script(s.as_bytes(),shape.as_bytes(),mode,&mut tmp).unwrap();
        assert_eq!(n,want.len() as i64,"{i} {s:?} {shape:?} {mode}");
        assert_eq!(&tmp[..n as usize],want.as_bytes(),"{i} {s:?} {shape:?} {mode}");
        let scheme=if i%2==0 {Some(shape.as_str())} else {None};
        let html=words[next(words.len())];
        let want=fragment_document("x",scheme,&shape,&s,html);
        let n=k::web_fragment_document(b"x",scheme.unwrap_or_default().as_bytes(),scheme.is_some(),shape.as_bytes(),s.as_bytes(),html.as_bytes(),&mut tmp).unwrap();
        assert_eq!(n,want.len() as i64,"{i} {s:?} {shape:?} {html:?}");
        assert_eq!(&tmp[..n as usize],want.as_bytes(),"{i} {s:?} {shape:?} {html:?}");
        count+=1;
    }
    println!("{count}");
}
