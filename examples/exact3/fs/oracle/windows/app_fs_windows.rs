struct Directory;
struct AppDirectories;
struct File;
struct GrantSet;
enum Operation {
    FsWrite { path: String },
}
type FsError = io::Error;
struct Kind {
    regular: bool,
}
const OPEN_WRONLY: u32 = 1;
const OPEN_CREAT: u32 = 4;
const OPEN_EXCL: u32 = 8;
fn error(e: impl std::fmt::Display) -> FsError {
    io::Error::other(e.to_string())
}
fn admit(_: &GrantSet, _: &Operation) -> io::Result<()> {
    answer(effect(2, 0))
}
fn token() -> io::Result<String> {
    answer(effect(5, 0))?;
    Ok("00".repeat(24))
}
impl AppDirectories {
    fn parse(&self, _: &str) -> io::Result<()> {
        answer(effect(1, 0))
    }
    fn parent(&self, _: &str) -> io::Result<(Directory, String)> {
        answer(effect(3, 0))?;
        Ok((Directory, "leaf".into()))
    }
}
impl Directory {
    fn kind(&self, _: &str) -> io::Result<Kind> {
        let c = effect(4, 0);
        if c != 3 {
            answer(c)?;
        }
        Ok(Kind { regular: c == 0 })
    }
    fn file(&self, _: &str, _: u32) -> io::Result<File> {
        answer(effect(6, 0))?;
        Ok(File)
    }
    fn rename(&self, _: &File, _: &str) -> io::Result<()> {
        answer(effect(10, 0))
    }
    fn unlink(&self, _: &str) -> io::Result<()> {
        answer(effect(12, 0))
    }
}
impl File {
    fn write_all(&mut self, _: &[u8]) -> io::Result<()> {
        answer(effect(7, 0))
    }
    fn sync_all(&self) -> io::Result<()> {
        answer(effect(8, 0))
    }
}
impl Drop for File {
    fn drop(&mut self) {
        let published = TRACE.with(|t| t.borrow().last() == Some(&(10, 0, 0)));
        effect(11, published as u32);
    }
}
// ORIGINAL 423-489
fn main() {
    let mut cases = vec![
        (vec![], 0, true),
        (vec![], 0, false),
        (vec![], 2, false),
        (vec![0, 0, 0, 2], 2, true),
        (vec![0, 0, 0, 3], 0, true),
        (vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5], 1, true),
    ];
    for i in 0..10 {
        let mut missing = vec![0; i];
        missing.push(2);
        cases.push((missing, 1, true));
        let mut answers = vec![0; i];
        answers.extend([5, 0, 22]);
        cases.push((answers, 1, true));
    }
    for (id, (answers, writes, publish)) in cases.into_iter().enumerate() {
        script(&answers);
        let result = AppDirectories
            .stage(&GrantSet, "app:/data/leaf")
            .and_then(|mut file| {
                for _ in 0..writes {
                    file.write_all(b"abc")?;
                }
                if publish {
                    file.publish_if(|| answer(effect(9, 0)))
                } else {
                    Ok(())
                }
            });
        let code = match result {
            Ok(()) => 0,
            Err(e) if e.to_string() == "write needs a regular file" => 3,
            Err(e) if e.to_string() == io::Error::from_raw_os_error(2).to_string() => 2,
            Err(e) if e.to_string() == io::Error::from_raw_os_error(5).to_string() => 5,
            Err(e) => panic!("unexpected failure {e}"),
        };
        println!("pub fn test_efs_stage_{id}() -> bool:");
        println!("\tvar s=EfsWinStep(request: 1, error: 0, index: 0)");
        TRACE.with(|t| {
            let events=t.borrow();
            let mut remaining=writes;
            for (i,&(req,index,status)) in events.iter().enumerate() {
                if req==7 { remaining-=1; }
                let next=if remaining>0 { 7 } else if publish { 8 } else { 11 };
                let more=i+1<events.len();
                println!("\tif s.request!={req} or s.index!={index}: return false");
                println!("\tif efs_win_stage(edit s:, result: {status}, next: {next})!={more}: return false");
            }
        });
        println!("\treturn s.request==0 and s.error=={code}\n");
    }
    for req in [0, 13] {
        println!("pub fn test_efs_stage_idle_{req}() -> bool:");
        println!("\tvar s=EfsWinStep(request: {req}, error: 5, index: 0)");
        println!("\tif efs_win_stage(edit s:, result: 4, next: 7): return false");
        println!("\treturn s.request=={req} and s.error==5\n");
    }
}
