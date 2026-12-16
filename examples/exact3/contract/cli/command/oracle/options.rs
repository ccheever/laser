use std::io::{BufRead,stdin};
fn hex(s:&str)->String {s.as_bytes().iter().map(|b|format!("{b:02x}")).collect()}
fn value(s:Option<&str>)->String {s.map(hex).unwrap_or_else(||"-".to_string())}
fn main(){
    for line in stdin().lock().lines(){
        let raw=line.unwrap();
        let args=raw.split_terminator('\0').map(str::to_owned).collect::<Vec<_>>();
        let Some(o)=options(&args) else {println!("-"); continue};
        let terminal=o.profile==contract_lower::Profile::Terminal;
        println!("{} {} {} {} {} {} {} {} {} {} {} {} {}",hex(o.input),value(o.output),
                 o.json,o.errors_only,o.map,o.stdin,value(o.stdin_as),value(o.entry),terminal,o.dev,
                 o.skip_typecheck,value(o.dep_root),value(o.target));
    }
}
