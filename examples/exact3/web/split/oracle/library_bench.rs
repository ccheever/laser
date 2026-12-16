// Both paths parse and resolve the same pair of modules with Oxc, then
// reparse the new bodies. Check the library and both edits before timing.
#[test]
fn web_split_library_cost() {
    use std::{hint::black_box, time::Instant};
    for width in [4,128] {
        let body=(0..width).map(|i| format!("let x{i}={i};function f{i}(){{return x{i}++}}"))
            .collect::<String>();
        let calls=(0..width).rev().map(|i|format!("f{i}();")).collect::<String>();
        let modules=BTreeMap::from([
            ("a",format!("{HEAD}{body}{calls}a()}}")),
            ("b",format!("{HEAD}{body}{calls}b()}}")),
        ]);
        let reserved=["regionPaths","regionOpening","regionLoaded","regionLoads","regionModule"];
        let expected=share(&modules,&reserved).unwrap().unwrap();
        assert_eq!(converted_share(&modules,&reserved).unwrap().unwrap(),expected);
        let bytes=expected.0.len()+expected.1.values().map(String::len).sum::<usize>();
        let run=|mode| {
            let mut total=0;
            let begin=Instant::now();
            for _ in 0..10 {
                let answer=if mode==0 {share(black_box(&modules),black_box(&reserved))}
                    else {converted_share(black_box(&modules),black_box(&reserved))};
                let (library,edits)=black_box(answer.unwrap().unwrap());
                total+=library.len()+edits.values().map(String::len).sum::<usize>();
            }
            let ns=begin.elapsed().as_nanos();
            assert_eq!(total,bytes*10);
            ns
        };
        for i in 0..10 {
            let mut ns=[0;2];
            for j in 0..2 {let k=(i+j)%2; ns[k]=run(k)}
            if i>0 {println!("SPLIT-LIB {width} {bytes} {} {}",ns[0],ns[1]);}
        }
    }
}
