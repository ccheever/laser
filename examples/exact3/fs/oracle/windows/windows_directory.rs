// ORIGINAL 2-12
const FILE_READ_DATA: u32 = 1;
const FILE_WRITE_DATA: u32 = 2;
const FILE_APPEND_DATA: u32 = 4;
const DELETE: u32 = 65536;
const FILE_OPEN: u32 = 1;
const FILE_CREATE: u32 = 2;
const FILE_OPEN_IF: u32 = 3;

struct Directory;
struct File;
impl File {
    fn metadata(&self) -> io::Result<&Self> { Ok(self) }
    fn is_file(&self) -> bool { true }
    fn write_all(&mut self, _: &[u8]) -> io::Result<()> { answer(effect(3, 0)) }
    fn sync_all(&self) -> io::Result<()> { answer(effect(4, 0)) }
}
impl Drop for File {
    fn drop(&mut self) { effect(8, 0); }
}
fn refuse(message: &str) -> io::Error { io::Error::other(message) }
thread_local! { static OPEN: std::cell::Cell<u64> = std::cell::Cell::new(0); }
fn open(_: &Directory, _: &str, access: u32, disposition: u32, _: bool) -> io::Result<File> {
    OPEN.with(|o| o.set((u64::from(disposition)<<32) | u64::from(access)));
    answer(effect(2, 0))?;
    Ok(File)
}
impl Directory {
// ORIGINAL 459-484
// ORIGINAL 628-660
    fn kind(&self, _: &str) -> io::Result<Kind> {
        let first = TRACE.with(|t| t.borrow().is_empty());
        let code = effect(if first { 1 } else { 6 }, 0);
        if code != 3 { answer(code)?; }
        Ok(Kind { directory: code == 3, regular: code == 0 })
    }
    fn rename(&self, _: &File, _: &str) -> io::Result<()> { answer(effect(7, 0)) }
    fn unlink(&self, _: &str) -> io::Result<()> { answer(effect(9, 0)) }
}
fn main() {
    for flags in 0..32 {
        script(&[]);
        drop(Directory.file("leaf", flags).unwrap());
        println!("pub fn test_efs_flags_{flags}() -> bool:\n\treturn efs_win_access({flags})=={}\n",
                 OPEN.with(|o| o.get()));
    }
    // Misuse of an already completed or unknown request is K-only.
    for req in [0,10] {
        println!("pub fn test_efs_idle_{req}() -> bool:");
        println!("\tvar s=EfsWinStep(request: {req}, error: 5, index: 0)");
        println!("\tif efs_win_write(edit s:, result: 4, token: b\"\"): return false");
        println!("\treturn s.request=={req} and s.error==5\n");
    }
    let valid = "09AFaf".repeat(8);
    let mut cases = vec![vec![], vec![2], vec![3], vec![5], vec![0, 5],
                         vec![0,0,0,0,0,2], vec![0,0,0,0,0,3], vec![0,0,0,0,0,0,0,0,5], vec![0,0,0,0,0,0,0,22,5]];
    for i in 2..7 {
        let mut events=vec![0;i];
        events.extend([5,0,22]);
        cases.push(events);
    }
    let mut inputs: Vec<_> = cases.into_iter().map(|v| (v,valid.clone())).collect();
    for n in [0,47,49] { inputs.push((vec![], "1".repeat(n))); }
    for c in ["/",":","@","G","`","g"] {
        inputs.push((vec![],format!("{c}{}", "1".repeat(47))));
        inputs.push((vec![],format!("{}{c}", "1".repeat(47))));
    }
    inputs.push((vec![5],String::new()));
    for (id,(events,token)) in inputs.into_iter().enumerate() {
        script(&events);
        let result=Directory.write_checked("leaf",b"x",&token,|| answer(effect(5,0)));
        let code=match result {
            Ok(()) => 0,
            Err(e) if e.to_string()=="invalid temporary-file token" => 6,
            Err(e) if e.to_string()=="filesystem entries must be regular files" => 3,
            Err(e) => e.raw_os_error().unwrap() as u32,
        };
        emit("win_write",id,1,&format!(", token: b{token:?}"),code);
    }
}
