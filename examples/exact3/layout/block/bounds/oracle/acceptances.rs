// The original test stops at its first unequal acceptance. Preserve
// both sides and continue through the remaining trees in this probe.
#[test]
fn compare_acceptances(){
    use std::io::Write;
    let dir=std::path::PathBuf::from(std::env::var_os("BLOCK_ACCEPTANCES").unwrap());
    for (index,tree) in Tree::ALL.into_iter().enumerate().take(Tree::SEAM){
        let cancelled=cancel(tree,Seed::None).map(|n|n as u64);
        let draw=1664525_u32.wrapping_mul(index as u32+1).wrapping_add(1013904223);
        let other=[320+(draw%91) as i32,412+((draw>>8)%83) as i32];
        for (which,widths) in [[390,430],other].into_iter().enumerate(){
            if which!=0 && cancelled.is_some(){continue}
            for (kind,slice) in [("step",1),("whole",u32::MAX)]{
                let sample=drive(tree,slice,widths,cancelled,true);
                assert_eq!(sample.accepted.len(),2);
                let stem=format!("{}-{which}-{kind}",tree.name());
                let path=dir.join(format!("{stem}.charges"));
                writeln!(std::fs::File::create(path).unwrap(),"{}",sample.charges).unwrap();
                for (i,(bytes,receipt)) in sample.accepted.into_iter().enumerate(){
                    std::fs::write(dir.join(format!("{stem}.{i}.layout")),bytes).unwrap();
                    std::fs::write(dir.join(format!("{stem}.{i}.receipt")),receipt).unwrap();
                }
            }
        }
    }
}
