use std::io::BufRead;
use std::process::ExitCode;
macro_rules! println { ($($x:tt)*) => {print!("H")} }
macro_rules! eprintln { ($($x:tt)*) => {print!("U")} }

fn emit(input:Option<&str>,name:Option<&str>,output:Option<&str>,flags:u32)->ExitCode {
    print!("R\t{flags}");
    for value in [input,name,output] {
        match value {
            None=>print!("\t-"),
            Some(arg)=>print!("\t+{arg}"),
        }
    }
    ExitCode::SUCCESS
}
fn fix_uses(input:&str)->ExitCode { emit(Some(input),None,None,256) }
fn main() {
    for line in std::io::stdin().lock().lines() {
        let line=line.unwrap();
        let args:Vec<String>=line.split_terminator('\0').map(str::to_owned).collect();
        let id=NAMES.iter().position(|v|args.first().is_some_and(|s|s==v)).map_or(0,|v|v+1);
        print!("{id}\t");
        let a=args.get(1..).unwrap_or_default();
        let _=match id {
            0 if args.len()==1 && matches!(args[0].as_str(),"--help"|"-h")=>{print!("H");ExitCode::SUCCESS},
            0=>{print!("U");ExitCode::from(2)},
            2=>check_cmd(a),
            5=>symbols(a),
            6=>sources(a),
            7=>fmt(a),
            8=>tests(a),
            9=>lean(a),
            12=>previews_cmd(a),
            13=>why_cmd(a),
            14=>gallery(a),
            16|17=>types(a,&args[0],"",|_|unreachable!()),
            _=>emit(None,None,None,0)
        };
        std::println!();
    }
}
