fn main(){
    let mut args=std::env::args_os().skip(1);
    let result=exact_static_web::build(&exact_static_web::Build{
        app:args.next().unwrap().into(),
        out:args.next().unwrap().into(),
        development:args.next().is_some(),
        fragment:None,
    });
    assert_eq!(result.exit_code,0,"{:?}",result.findings);
}
