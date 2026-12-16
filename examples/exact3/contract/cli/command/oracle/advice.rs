use contract::CompileError;
use std::io::BufRead;
struct Findings{ findings: Vec<CompileError>, newer: Option<()> }
fn error(id:&str,line:u32)->CompileError {
    CompileError {pass:"test",id:id.into(),message:"".into(),
        span:contract_syntax::Span::point(line,1),file:None,related:Box::new([])}
}
fn main(){
    for line in std::io::stdin().lock().lines(){
        let line=line.unwrap();
        let mut pieces=line.split_whitespace();
        let n=pieces.next().unwrap().parse::<usize>().unwrap();
        let state=pieces.next().unwrap().parse::<usize>().unwrap();
        let mut errors:Vec<_>=pieces.map(|s|{
            let (id,number)=s.split_once(':').unwrap();
            error(id,number.parse().unwrap())
        }).collect();
        let findings=errors.split_off(n);
        let surfaces=if state==2 {Err(findings)} else {
            Ok(Findings{findings,newer:(state==1).then_some(())})
        };
        let compiled:Result<(),_>=if n==0 {Ok(())} else {Err(errors)};
        let json=true;
        let session=();
        ORIGINAL_SURFACE
        if let Ok(())=compiled {println!("0 {:?}",refused.iter().map(|e|e.span.line).collect::<Vec<_>>());continue}
        if let Err(mut errors)=compiled {
            ORIGINAL_CAP
            let mut all=leading;
            all.extend(errors);
            println!("{words} {:?}",all.iter().map(|e|e.span.line).collect::<Vec<_>>());
        }
    }
}
fn print_errors(_:(),_:&[CompileError]){unreachable!()}
