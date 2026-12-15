// Pure operation dispatch. K chooses the path, operation and next request.
use std::{fs,path::{Path,PathBuf}};
pub type Completion=(String,u32,String,Vec<(Option<String>,String)>);

pub fn perform(op:&str,path:&str,alias:fn(&Path)->Result<PathBuf,String>)->Completion {
    let p=Path::new(path);
    let mut entries=vec![];
    let mut value=String::new();
    let result=(|| -> Result<u32,String> {
        Ok(match op {
            "test"=>if p.try_exists().map_err(|e|e.to_string())? {8} else {0},
            "have"=>if p.exists(){8}else{0},
            "stat"=>{
                let m=fs::symlink_metadata(p).map_err(|e|e.to_string())?;
                if m.is_file(){1}else if m.is_dir(){2}else if m.is_symlink(){3}else{4}
            }
            "link"|"alia"=>{
                let link=if op=="link"{fs::read_link(p).map_err(|e|e.to_string())?}else{alias(p)?};
                value=link.into_os_string().into_string().map_err(|_|"non-UTF-8 link")?;
                6
            }
            "list"=>{
                for e in fs::read_dir(p).map_err(|e|e.to_string())? {
                    entries.push(match e {
                        Ok(e)=>(e.file_name().into_string().ok(),String::new()),
                        Err(e)=>(None,e.to_string()),
                    });
                }
                7
            }
            _=>panic!("bad K filesystem operation"),
        })
    })();
    let kind=result.unwrap_or_else(|e|{value=e;5});
    (path.to_string(),kind,value,entries)
}
