let observed=std::fs::read(std::path::Path::new(env!("TMPDIR")).join("observed.bin")).unwrap();
let words:Vec<_>=observed.chunks_exact(4).map(|w|u32::from_le_bytes(w.try_into().unwrap())).collect();
let mut i=0;
while i<words.len() {
    let end=i+1+words[i]as usize;
    emit(&words[i+1..end]);
    i=end;
}
