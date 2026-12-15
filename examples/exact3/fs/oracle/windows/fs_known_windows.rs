struct Directory(u32);
impl Directory {
    fn delete(self) -> io::Result<()> { answer(effect(2,self.0-1)) }
    fn file(&self, _: &str, _: u32) -> io::Result<File> { answer(effect(2,0))?; Ok(File) }
    fn rename_new(&self, _: &File, _: &str) -> io::Result<()> { answer(effect(6,0)) }
}
struct File;
impl File {
    fn write_all(&mut self, _: &[u8]) -> io::Result<()> { answer(effect(3,0)) }
    fn sync_all(&self) -> io::Result<()> { answer(effect(4,0)) }
}
impl Drop for File { fn drop(&mut self) { effect(8,0); } }
mod windows_directory {
    use super::*;
    pub(super) fn delete(_: &File) -> io::Result<()> { answer(effect(7,0)) }
}
fn token() -> io::Result<String> { answer(effect(1,0))?; Ok("00".repeat(24)) }
const OPEN_WRONLY: u32=1;
const OPEN_CREAT: u32=4;
const OPEN_EXCL: u32=8;
// ORIGINAL 68-116
fn dirs(id: usize, n: usize, answers: &[u32]) {
    let parts:Vec<String>=(0..n).map(|i| format!("dir{i}")).collect();
    script(answers);
    let result=mkdir(Directory(0),&parts,|parent,part| {
        assert_eq!(part,format!("dir{}",parent.0));
        answer(effect(1,parent.0))?;
        Ok(Directory(parent.0+1))
    });
    let code=match result {
        Ok(()) => 0,
        Err(e) => {
            assert_eq!(e.kind(),io::Error::from_raw_os_error(5).kind());
            assert!(e.to_string().ends_with(&io::Error::from_raw_os_error(5).to_string()));
            5
        }
    };
    println!("pub fn test_efs_dirs_{id}() -> bool:");
    println!("\tvar s=EfsWinStep(request: 3, error: 0, index: 0)");
    println!("\tvar a: FixedArray[u64, 5]=fixed_new()");
    println!("\tif efs_win_mkdir(edit s:, result: 0, held: 0, edit slots: a.as_mut_slice().take_mut({n}))!={}: return false",n>0);
    TRACE.with(|t| {
        let events=t.borrow();
        for (i,&(req,index,status)) in events.iter().enumerate() {
            let more=i+1<events.len();
            let held=4294967297u64+index as u64;
            println!("\tif s.request!={req} or s.index!={index}: return false");
            if req==2 { println!("\tif a[{index}]!={held}: return false"); }
            println!("\tif efs_win_mkdir(edit s:, result: {status}, held: {held}, edit slots: a.as_mut_slice().take_mut({n}))!={more}: return false");
            let expected=if req==1 && status==0 {held} else if req==2 {status as u64} else {0};
            println!("\tif a[{index}]!={expected}: return false");
        }
    });
    println!("\treturn s.request==0 and s.error=={code}\n");
}
fn main() {
    // K-only misuse. A stale completion must not edit a held slot.
    for (req,idx) in [(0,0),(4,1),(1,2),(2,3)] {
        println!("pub fn test_efs_dirs_stale_{idx}() -> bool:");
        println!("\tvar s=EfsWinStep(request: {req}, error: 5, index: {idx})");
        println!("\tvar a: FixedArray[u64, 2]=fixed_new()");
        println!("\tif efs_win_mkdir(edit s:, result: 22, held: 7, edit slots: a.as_mut_slice()): return false");
        println!("\treturn s.request=={req} and s.index=={idx} and s.error==5 and a[0]==0 and a[1]==0\n");
    }
    dirs(0,0,&[]);
    dirs(1,1,&[]);
    dirs(2,5,&[]);
    for i in 0..5 {
        let mut events=vec![0;i];
        events.push(5);
        dirs(3+i,5,&events);
        events.extend([22,0,13,22]);
        dirs(8+i,5,&events);
    }
    let mut cases=vec![vec![],vec![0,0,0,0,0,0,22]];
    for i in 0..6 {
        let mut events=vec![0;i];
        events.extend([5,22,13]);
        cases.push(events);
    }
    for (id,answers) in cases.into_iter().enumerate() {
        script(&answers);
        let result=atomic(&Directory(0),"leaf",b"x",|| answer(effect(5,0)));
        let code=result.err().map_or(0,|e| e.raw_os_error().unwrap() as u32);
        emit("win_exclusive",id,1,"",code);
    }
    for req in [0,9] {
        println!("pub fn test_efs_exclusive_idle_{req}() -> bool:");
        println!("\tvar s=EfsWinStep(request: {req}, error: 5, index: 0)");
        println!("\tif efs_win_exclusive(edit s:, result: 4): return false");
        println!("\treturn s.request=={req} and s.error==5\n");
    }
}
