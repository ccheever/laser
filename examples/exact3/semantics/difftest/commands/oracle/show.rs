fn dt_show(args:&[String])->Option<u64>{
    let mut seed=[0];
    let arg=args.get(1).map_or(&[][..],|s|s.as_bytes());
    contract_difftest::dt_ffi::dt_cli_show(arg,&mut seed).unwrap().then_some(seed[0])
}
