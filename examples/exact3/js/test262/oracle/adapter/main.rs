pub fn launch(es:bool) {
    let args:Vec<String>=std::env::args().skip(1).collect();
    let first=args.first().map_or(&[][..],String::as_bytes);
    let second=args.get(1).map_or(&[][..],String::as_bytes);
    let command=if es {crate::ffi::t262_es2024_main} else {crate::ffi::t262_ibex3_main};
    let request=command(first,second,args.len()>1).unwrap();
    match request>>8 {
        0=>dispatch(&crate::ibex3::Ibex3,&args,request&255),
        1=>dispatch(&crate::ibex3::Ibex3Es2024,&args,request&255),
        _=>unreachable!()
    }
}

pub fn main_for<E:Engine>(engine:&E) {
    let args:Vec<String>=std::env::args().skip(1).collect();
    let command=crate::ffi::t262_command(args.first().map_or(&[],String::as_bytes),
        args.get(1).map_or(&[],String::as_bytes),args.len()>1).unwrap();
    dispatch(engine,&args,command)
}

fn dispatch<E:Engine>(engine:&E,args:&[String],command:u32) {
    let result=match command {
