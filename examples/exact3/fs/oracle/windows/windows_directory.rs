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
    fn metadata(&self) -> io::Result<&Self> {
        Ok(self)
    }
    fn is_file(&self) -> bool {
        true
    }
    fn write_all(&mut self, _: &[u8]) -> io::Result<()> {
        answer(effect(3, 0))
    }
    fn sync_all(&self) -> io::Result<()> {
        answer(effect(4, 0))
    }
}
impl Drop for File {
    fn drop(&mut self) {
        effect(8, 0);
    }
}
fn refuse(message: &str) -> io::Error {
    io::Error::other(message)
}
thread_local! { static OPEN: std::cell::Cell<u64> = std::cell::Cell::new(0); }
fn open(_: &Directory, _: &str, access: u32, disposition: u32, _: bool) -> io::Result<File> {
    OPEN.with(|o| o.set((u64::from(disposition) << 32) | u64::from(access)));
    answer(effect(2, 0))?;
    Ok(File)
}
impl Directory {
// ORIGINAL 459-484
// ORIGINAL 628-660
    fn kind(&self, _: &str) -> io::Result<Kind> {
        let first = TRACE.with(|t| t.borrow().is_empty());
        let code = effect(if first { 1 } else { 6 }, 0);
        if code != 3 {
            answer(code)?;
        }
        Ok(Kind {
            directory: code == 3,
            regular: code == 0,
        })
    }
    fn rename(&self, _: &File, _: &str) -> io::Result<()> {
        answer(effect(7, 0))
    }
    fn unlink(&self, _: &str) -> io::Result<()> {
        answer(effect(9, 0))
    }
}
fn main() {
    documents::cases();
    for flags in 0..32 {
        script(&[]);
        drop(Directory.file("leaf", flags).unwrap());
        println!(
            "pub fn test_efs_flags_{flags}() -> bool:\n\treturn efs_win_access({flags})=={}\n",
            OPEN.with(|o| o.get())
        );
    }
    // Misuse of an already completed or unknown request is K-only.
    for req in [0, 10] {
        println!("pub fn test_efs_idle_{req}() -> bool:");
        println!("\tvar s=EfsWinStep(request: {req}, error: 5, index: 0)");
        println!("\tif efs_win_write(edit s:, result: 4, token: b\"\"): return false");
        println!("\treturn s.request=={req} and s.error==5\n");
    }
    let valid = "09AFaf".repeat(8);
    let mut cases = vec![
        vec![],
        vec![2],
        vec![3],
        vec![5],
        vec![0, 5],
        vec![0, 0, 0, 0, 0, 2],
        vec![0, 0, 0, 0, 0, 3],
        vec![0, 0, 0, 0, 0, 0, 0, 0, 5],
        vec![0, 0, 0, 0, 0, 0, 0, 22, 5],
    ];
    for i in 2..7 {
        let mut events = vec![0; i];
        events.extend([5, 0, 22]);
        cases.push(events);
    }
    let mut inputs: Vec<_> = cases.into_iter().map(|v| (v, valid.clone())).collect();
    for n in [0, 47, 49] {
        inputs.push((vec![], "1".repeat(n)));
    }
    for c in ["/", ":", "@", "G", "`", "g"] {
        inputs.push((vec![], format!("{c}{}", "1".repeat(47))));
        inputs.push((vec![], format!("{}{c}", "1".repeat(47))));
    }
    inputs.push((vec![5], String::new()));
    for (id, (events, token)) in inputs.into_iter().enumerate() {
        script(&events);
        let result = Directory.write_checked("leaf", b"x", &token, || answer(effect(5, 0)));
        let code = match result {
            Ok(()) => 0,
            Err(e) if e.to_string() == "invalid temporary-file token" => 6,
            Err(e) if e.to_string() == "filesystem entries must be regular files" => 3,
            Err(e) => e.raw_os_error().unwrap() as u32,
        };
        emit("win_write", id, 1, &format!(", token: b{token:?}"), code);
    }
}

mod documents {
    use super::{answer, effect, io, refuse, script, FILE_OPEN, FILE_READ_DATA, TRACE};
    enum Walk {
        App,
    }
    struct Directory(File, bool, Walk);
    struct File(bool);
    struct Meta(u32);
    fn validate(_: &File) -> io::Result<()> {
        answer(effect(1, 0))
    }
    fn open(_: &Directory, leaf: &str, access: u32, disp: u32, create: bool) -> io::Result<File> {
        assert_eq!(
            (leaf, access, disp, create),
            ("f", FILE_READ_DATA, FILE_OPEN, false)
        );
        answer(effect(4, 0))?;
        Ok(File(false))
    }
    impl File {
        fn metadata(&self) -> io::Result<Meta> {
            let k = effect(if self.0 { 2 } else { 5 }, 0);
            if k > 3 {
                answer(k)?;
            }
            Ok(Meta(k))
        }
        fn try_clone(&self) -> io::Result<Self> {
            answer(effect(3, 0))?;
            Ok(File(true))
        }
    }
    impl Meta {
        fn is_dir(&self) -> bool {
            self.0 == 2
        }
        fn is_file(&self) -> bool {
            self.0 == 1
        }
    }
    impl Directory {
// ORIGINAL 329-335
// ORIGINAL 340-350
    }
    pub fn cases() {
        let mut id = 0;
        for root in [true, false] {
            for events in [
                vec![5],
                vec![0, 22],
                vec![0, 1],
                vec![0, 2],
                vec![0, 3],
                vec![0, 2, 5],
            ] {
                script(&events);
                let result = if root {
                    Directory::selected(&File(true)).map(drop)
                } else {
                    Directory(File(true), true, Walk::App)
                        .document_file("f")
                        .map(drop)
                };
                let code = match result {
                    Ok(()) => 0,
                    Err(e) if e.to_string() == "document root must be a directory" => 101,
                    Err(e)
                        if e.kind() == io::ErrorKind::IsADirectory && e.to_string() == "EISDIR" =>
                    {
                        102
                    }
                    Err(e) if e.to_string() == "document must be a regular file" => 103,
                    Err(e) => e.raw_os_error().unwrap(),
                };
                let first = if root { 1 } else { 4 };
                println!("pub fn test_efs_doc_open_{id}() -> bool:");
                println!("\tvar s=EfsWinStep(request: {first}, error: 0, index: 0)");
                TRACE.with(|t| {
                    let events=t.borrow();
                    for (i,&(req,_,raw)) in events.iter().enumerate() {
                        let (err,kind)=if (req==2||req==5)&&raw<=3 {(0,raw)} else {(raw,0)};
                        println!("\tif s.request!={req}: return false");
                        println!("\tif efs_win_document(edit s:, result: {err}, kind: {kind})!={}: return false",i+1<events.len());
                    }
                });
                println!("\treturn s.request==0 and s.error=={code}\n");
                id += 1;
            }
        }
        for req in [0, 6] {
            println!("pub fn test_efs_doc_idle_{req}() -> bool:");
            println!("\tvar s=EfsWinStep(request: {req}, error: 7, index: 0)");
            println!("\tif efs_win_document(edit s:, result: 5, kind: 2): return false");
            println!("\treturn s.request=={req} and s.error==7\n");
        }
    }
}
