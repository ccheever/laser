fn outcome<T>(f:impl FnOnce()->T+std::panic::UnwindSafe)->Result<T,String>{
    std::panic::catch_unwind(f).map_err(|p|{
        p.downcast_ref::<String>().map(String::as_str)
            .or_else(||p.downcast_ref::<&str>().copied()).unwrap().to_owned()
    })
}
fn main(){
    use std::io::BufRead;
    let arg=std::env::args().nth(2).unwrap_or_default();
    std::panic::set_hook(Box::new(|p|{
        if p.to_string().contains("draw mismatch"){eprintln!("{p}");}
    }));
    let file=std::fs::File::open(std::env::args().nth(1).unwrap()).unwrap();
    let mut totals=[0usize;3];
    for line in std::io::BufReader::new(file).lines(){
        let line=line.unwrap();
        let (k,s)=line.split_at(1);
        let i=match k{
            "p"=>{controls::drawn::stored(s,arg=="para");0}
            "e"=>{controls::drawn_flex::stored(s,true,arg=="edge");1}
            _=>{controls::drawn_flex::stored(s,false,arg=="draw");2}
        };
        totals[i]+=1;
    }
    controls::drawn_flex::bounds();
    let mut seed=37u64;
    let mut next=||{
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed>>32) as usize
    };
    let mut observed=[0usize;4];
    for i in 0..1_000_000 {
        let mut s=String::new();
        let mut depth=0;
        let balanced=i%2==0;
        for _ in 0..next()%32 {
            let mut t=next()%20;
            if balanced && t>=3 && t<6 && depth==0 {t+=3;}
            if t<3 {depth+=1;}
            if (3..6).contains(&t) && depth>0 {depth-=1;}
            s.push(['[','{','(',']','}',')','@','%','!','~',' ','\0','\n','ב','🙂','x','é','。','\t','a'][t]);
        }
        if balanced {for _ in 0..depth{s.push(']');}}
        let mode=if i%257==0 {usize::MAX} else {next()%7};
        observed[controls::drawn::compare(&s,next() as u16,mode,next()%2==0,false)]+=1;
    }
    println!("{}",serde_json::json!({"stored":totals,"generated_success_underflow_unclosed_mode":observed}));
}
