// The actual paths and worker binary stay outside the test. Replay the
// four host calls at the same boundaries in both implementations.
use std::path::{Path as DrawPath,PathBuf as DrawPathBuf};
use std::cell::RefCell;
#[derive(Default)]
struct DrawHost {
    hourly:Option<std::ffi::OsString>,
    failure:bool,
    calls:Vec<String>
}
thread_local! {
    static DRAW_HOST:RefCell<DrawHost>=RefCell::new(DrawHost::default());
}
fn raise_open_file_limit() {
    DRAW_HOST.with(|x| x.borrow_mut().calls.push("limit".into()));
}
fn draw_env(key:&str)->Option<std::ffi::OsString> {
    DRAW_HOST.with(|x|{
        x.borrow_mut().calls.push(key.into());
        x.borrow().hourly.clone()
    })
}
fn draw_build(app:&DrawPath,target:Option<&DrawPath>)->std::result::Result<DrawPathBuf,String> {
    DRAW_HOST.with(|x|{
        let mut x=x.borrow_mut();
        x.calls.push(format!("build {:?} {:?}",app,target));
        if x.failure {Err("drawing build failed\ncargo diagnostic".to_string())}
        else {Ok(app.join("data/drawers"))}
    })
}
fn built_drawing(app:&DrawPath)->std::result::Result<DrawPathBuf,String> {
    draw_build(app,None)
}
fn built_drawing_in(app:&DrawPath,target:&DrawPath)->std::result::Result<DrawPathBuf,String> {
    draw_build(app,Some(target))
}
fn worker_cases() {
    use std::os::unix::ffi::OsStringExt;
    for target in [None,Some(DrawPath::new("other")),Some(DrawPath::new(""))] {
        for hourly in [None,Some("hourly".into()),Some("".into()),
                       Some(std::ffi::OsString::from_vec(vec![0xff,b'x']))] {
            for failed in [false,true] {
                DRAW_HOST.with(|x|*x.borrow_mut()=DrawHost{hourly:hourly.clone(),failure:failed,calls:vec![]});
                let answer=drawing_worker(DrawPath::new("app"),target).map_err(|e|e.to_string());
                let calls=DRAW_HOST.with(|x|x.borrow().calls.clone());
                let mut op=0;
                if let Some(s)=calls.last() {
                    if s=="build \"app\" None" {op=3;}
                    else if let Some(path)=target {
                        if s==&format!("build \"app\" {:?}",Some(path)){op=4;}
                    } else if s==&format!("build \"app\" {:?}",hourly.as_deref().map(DrawPath::new)) {op=5;}
                }
                println!("{}",json!({"worker_calls":calls,"target":target,"hourly":hourly.as_ref().map(|s|hex(s.as_encoded_bytes())),
                    "op":op,"fail":failed,"result":answer}));
            }
        }
    }
}
