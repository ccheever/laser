pub fn observe(args: &[String]) -> Option<[u32;8]> {
    let opt = options(args)?;
    let index = |v: Option<&str>| {
        let Some(v) = v else {return u32::MAX};
        let mut at = 0;
        for a in args {
            if std::ptr::eq(v, a.as_str()) {return at;}
            at += a.len() as u32 + 1;
        }
        panic!("not borrowed from argv")
    };
    let flags = [opt.json,opt.errors_only,opt.map,opt.stdin,opt.dev,opt.skip_typecheck]
        .iter().enumerate().fold(0, |f,(i,v)| f | ((*v as u32)<<i));
    Some([index(Some(opt.input)), index(opt.output),flags,index(opt.stdin_as),index(opt.entry),
        matches!(opt.profile,contract_lower::Profile::Terminal) as u32,index(opt.dep_root),index(opt.target)])
}

pub fn timed(args: &[String]) -> bool {
    std::hint::black_box(options(args)).is_some()
}
pub fn width() -> usize {size_of::<Option<Options>>()}
