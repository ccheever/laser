pub(crate) fn refuse_empty_tests(text: &str, output: &mut Output, blocking: bool, targets: &Targets) {
    use std::io::Write;
    let log=output.log.clone();
    let success=output.success;
    rust_refuse(text,output,blocking,targets);
    let mut file=std::fs::OpenOptions::new().append(true).open(std::env::var_os("ART_VECTORS").unwrap()).unwrap();
    let known: Vec<_> = targets.0.iter().flat_map(|(manifest,w)| {
        w.kinds.iter().map(move |((source,name),kind)| (manifest,source,name,kind.map(|k| k as u32+1)))
    }).collect();
    writeln!(file,"{}",serde_json::json!(["evidence",text,[log,blocking,success,known,output.success,output.code,output.log]])).unwrap();
}
