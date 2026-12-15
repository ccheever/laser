use std::path::Path;
use std::os::unix::ffi::OsStrExt;

pub(crate) fn walk(root:&Path,gate:bool,mut publish:impl FnMut(&Path)->Result<(),String>)->Result<(),String>{
    let mut path=root.to_path_buf();
    let mut handles=Vec::<std::fs::ReadDir>::new();
    let mut job=[0;3];
    let mut failure=None;
    let mut reply=0;
    loop {
        let op=crate::dt_ffi::dt_directory(gate,path.as_os_str().as_bytes(),reply,&mut job).unwrap();
        assert_eq!(job[1] as usize,handles.len());
        let result=match op {
            0=>return Ok(()),
            1=>Ok(path.is_file() as u32),
            2=>std::fs::read_dir(&path).map(|d|{handles.push(d);0})
                .map_err(|e|if gate{e.to_string()}else{format!("{}: {e}",path.display())}),
            3=>match handles.last_mut().unwrap().next() {
                Some(Ok(entry))=>{path=entry.path();Ok(0)}
                Some(Err(e))=>Err(e.to_string()),
                None=>Ok(1),
            },
            4=>Ok(path.is_dir() as u32),
            5=>publish(&path).map(|_|0),
            6=>{drop(handles.pop().unwrap());Ok(0)}
            7=>return Err(failure.unwrap()),
            _=>unreachable!(),
        };
        reply=match result {
            Ok(value)=>value,
            Err(error)=>{failure.get_or_insert(error);2}
        }
    }
}
