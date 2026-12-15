fn region_cases(out:&mut std::fs::File){
    use std::io::Write;
    use crate::keyframes::Limit;
    for (limit,code) in [(Limit::Visits,1),(Limit::Depth,2),(Limit::Bytes,3)]{
        for (line,col) in [(1,2),(100,50),(65535,9999)]{
            let span=Span::point(line,col);
            writeln!(out,"key\t{code}\t{line}\t{col}\t{}",limit.diagnostic(span)).unwrap();
        }
    }
}
