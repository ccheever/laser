#[allow(dead_code)]
mod cause;
mod refusal;
include!("declarations.rs");
include!("integers.rs");
use exact_game_data::refusal::Fragment;
pub struct Error(pub Fragment);
fn sample(err:Error){
    use exact_game_data::refusal::Argument;
    let mut numbers=[0u64;3];
    let mut strings=[String::new(),String::new(),String::new()];
    for (i,arg) in err.0.data.arguments.iter().enumerate(){
        match arg {
            Argument::Unsigned(n)=>numbers[i]=*n,
            Argument::Text(s)=>strings[i]=s.to_string(),
            Argument::Owned(s)=>strings[i]=s.clone(),
            Argument::Nested(inner)=>{
                assert_eq!(inner.code,"E0926");
                strings[i]=refusal::frame_messages().0.to_string();
            }
            _=>panic!("unexpected argument"),
        }
    }
    let mut w=exact_game_data::Writer::new();
    w.u32(err.0.data.code[1..].parse().unwrap());
    for n in numbers{w.u64(n);}
    for t in strings{w.str(&t);}
    w.raw(err.0.to_string().as_bytes());
    vector("refusal",w.as_bytes());
}
fn errors(){
    declarations();
    for (i,e) in integers().into_iter().enumerate(){
        let f=cause::int(e);
        words("cause",&[i as u64,f.data.code[1..].parse().unwrap()]);
    }
}
