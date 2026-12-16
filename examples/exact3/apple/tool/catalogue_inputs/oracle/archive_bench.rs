use std::hint::black_box;

macro_rules! batch {
    ($arm:ident, $sim:expr) => {{
        let mut rows=$arm::rows($sim);
        for (t,d,p) in [("t\0u","d","p"),("t","d\0","p"),("t","d","\0")] {
            for prefix in [false,true] {
                rows.push($arm::archive(prefix,black_box(t),black_box(d),black_box(p)));
            }
        }
        let flags=$arm::flags(black_box("rust-vectors-admission-images"),true);
        rows.push($arm::push(&flags));
        rows
    }}
}

fn main(){
    for sim in [false,true] {assert_eq!(batch!(linked,sim),batch!(reference,sim))}
    let k=std::env::args().nth(1).unwrap()=="k";
    let mut count=0;
    let start=std::time::Instant::now();
    for i in 0..2000 {
        let sim=black_box(i%2==0);
        let rows=if k {batch!(linked,sim)} else {batch!(reference,sim)};
        count+=black_box(rows).len();
    }
    let elapsed=start.elapsed().as_nanos();
    assert_eq!(count,2000*57);
    println!("{elapsed}");
}
