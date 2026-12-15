// Each observation is one output write. The external collector deduplicates
// pure calls after the process exits. The layout library has no shared state.
pub fn record<V:Wire+Copy>(args:&[u32], v:V)->V {
    use std::io::Write;
    let mut words=[0u32;30];
    words[0]=0x3147424c;
    words[1..17].copy_from_slice(&input(args));
    words[17..29].copy_from_slice(&v.encode());
    words[29]=0x2147424c;
    std::io::stdout().write_all(words.map(u32::to_le_bytes).as_flattened()).unwrap();
    v
}
