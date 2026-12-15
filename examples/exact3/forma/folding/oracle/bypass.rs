// Run the same public calls in the stock and instrumented binaries.
use exact_forma::*;
fn main(){
    let v=Vocab::default();
    let src="forma t\n\ndials\n  accent: color = #ff0000\n\ntheme\n  ink = accent\n  ground = #000000\n";
    let mut f=check(src,&v).unwrap();
    println!("{:?} {:?}",f.ir(),f.value("ground",0));
    println!("{:?} {:?}",f.tuple(&[]),ratio("#fffFFF","#000000"));
    f.tokens[1].role=Some("Canvas".into());
    println!("{:?}",white_over(&f.tokens,"Canvas"));
    println!("{:?}",fallback(f.tokens[0].values[0].color().unwrap(),&v));
    println!("{} {}",within_bounds("calc(1px)"),exports_names("canvas","abc",Some("Canvas")));
    println!("{:?}",Vocab::named_lengths([("title1","T")],["hairline"]));
    println!("{} {:?}",bounded_words("a".repeat(1025)),over_name(&"b".repeat(4097)));
    for body in ["x = bad\n  y = not_defined","a = icon(sf \"star\")\n  b = a","ink = #fff\n  ink = #000"]{
        let result=check(&format!("forma t\n\ntheme\n  {body}\n"),&v);
        for e in result.unwrap_err(){println!("{e}")}
    }
    let d=parse("forma other\n\ntheme\n  fg = #112233\n").unwrap();
    for _ in 0..2{println!("{}",check_design_cached(d.clone(),&v).unwrap().ir())}
}
