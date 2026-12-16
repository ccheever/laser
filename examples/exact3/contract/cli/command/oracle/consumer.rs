
fn injected(name:&str) -> bool {
    let mode=std::env::var("PROBE_MODE").unwrap_or_default();
    if mode.is_empty() || std::env::var("PROBE_ENTRY").as_deref()!=Ok(name) {return false;}
    std::fs::write("visited",name).unwrap();
    if mode=="stock" {
        // Execute the unmodified command on this same fixture and argv
        // after K has already produced an answer. The stdout policy hook
        // runs after flush, so in that one case keep the existing bytes.
        let mut cmd=std::process::Command::new(std::env::var_os("PROBE_STOCK").unwrap());
        cmd.args(std::env::args_os().skip(1));
        if name=="cli_command_stdout" {cmd.stdout(std::process::Stdio::null());}
        std::process::exit(cmd.status().unwrap().code().unwrap());
    }
    true
}
