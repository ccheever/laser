def install(src, span):
    path = src/"ipc.rs"
    s = span(path.read_text(), "    if body.len() < 4 {", "    let header: WireHeader", """
    let hdr_len=match crate::tui_abi::ffi::tui_build_frame(body,true).unwrap() {
        1=>return Err("truncated control frame".into()),
        2=>return Err("control frame header exceeds body".into()),
        end=>end as usize-4,
    };""")
    s = span(s, "        while self.read_buf.len() >= 4 {", "            let frame =", """
        loop {
            let len=match crate::tui_abi::ffi::tui_build_frame(&self.read_buf,false).unwrap() {
                0=>break,
                3=>{self.closed=true;self.read_buf.clear();break},
                end=>end as usize-4,
            };""")
    path.write_text(s)
    path = src/"supervisor.rs"
    path.write_text(span(path.read_text(), "fn should_skip_dir_name(", "fn walk_ts_dir(", """
fn should_skip_dir_name(name:&str)->bool{
    crate::tui_abi::ffi::tui_build_watch(name.as_bytes()).unwrap()==2
}
fn is_watched_ts_file(path:&Path)->bool{
    path.file_name().is_some_and(|s|
        crate::tui_abi::ffi::tui_build_watch(s.as_encoded_bytes()).unwrap()==1)
}"""))
    lib = src/"lib.rs"
    lib.write_text(lib.read_text()+"\npub use tui_abi::ffi::{tui_build_options,tui_build_embed};\n")
    path = src/"bin/exact_tui_build.rs"
    s = span(path.read_text(), "    if let Some((src, mount)) = raw.split_once", "fn parse_args(", """
    let n=exact_tui_stub::tui_build_embed(raw.as_bytes()).unwrap() as usize;
    (PathBuf::from(&raw[..n]),raw.get(n+1..).map(str::to_string))
}""")
    path.write_text(span(s,"    if positional.len() != 2 {","    Ok(BuildOpts {", """
    match exact_tui_stub::tui_build_options(positional.len() as u64,dev_mode,output.is_some(),!kernels.is_empty(),watch).unwrap(){
        0=>(),
        1=>return Err("expected <terminal.contract> and <app.ts>".into()),
        2=>return Err("missing -o <out-bin>".into()),
        3=>return Err("--kernel is only supported in `exact-tui-build dev` mode".into()),
        4=>return Err("--kernel cannot be combined with --no-watch".into()),
        _=>unreachable!()
    }"""))
