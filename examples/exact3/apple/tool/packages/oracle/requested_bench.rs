pub(super) fn bench(){
    use std::hint::black_box;
    let id="local/example-project";
    for size in [1usize,12,48] {
        for label in ["match","miss"] {
            let mut plan=Plan{strings:vec![],views:vec![]};
            let mut schema=Schema{views:vec![]};
            for k in 0..size{
                let name=format!("View{k}");
                plan.push(id,local::view_tag(id,&name));
                schema.views.push(Decl{name});
            }
            if label=="miss" {plan.push(id,"missing".into());}
            let k=||port(black_box(&plan),id,black_box(&schema));
            let r=||reference(black_box(&plan),id,black_box(&schema));
            assert_eq!(k(),r());
            #[cfg(meter)]
            super::report(label,size,super::bytes::measure(k),super::bytes::measure(r));
            #[cfg(not(meter))]
            {
                let reps=60000/(size*(size+1));
                let time=|f:&dyn Fn()->Result<(),String>|{
                    let t=std::time::Instant::now();
                    for _ in 0..reps{drop(black_box(f()));}
                    t.elapsed().as_nanos()
                };
                for i in 0..17{
                    let (a,b)=if i%2==0{(time(&k),time(&r))}else{let b=time(&r);(time(&k),b)};
                    println!("{label} {size} {reps} {a} {b}");
                }
            }
        }
    }
}
