use std::{cell::RefCell,ffi::OsString,os::unix::ffi::OsStringExt};
thread_local! {
    static GETENV:RefCell<([Option<OsString>;3],Vec<String>)>=RefCell::new(([None,None,None],vec![]));
}

// An isolated environment provider. Record all reads, including absent
// answers. No process-wide environment or live cache directory is edited.
fn machine_read(key:&str)->Option<OsString> {
    GETENV.with_borrow_mut(|(values,log)|{
        log.push(key.to_owned());
        values[match key {
            "EXACT_APPLE_CATALOGUE_CACHE"=>0,"HOME"=>1,"XDG_CACHE_HOME"=>2,_=>panic!("{key}"),
        }].clone()
    })
}

fn machine_cases() {
    let empty=Some(&b""[..]);
    let normal=Some(&b"/dir"[..]);
    let relative=Some(&b"rel"[..]);
    let root=Some(&b"/"[..]);
    for mac in [true,false] {
        for values in [
            [None,None,None], [empty,normal,normal], [normal,None,None], [relative,normal,root],
            [root,normal,normal], [Some(b"/opt/x//../y"),None,relative],
            [None,None,normal], [None,None,relative], [None,normal,None],
            [None,normal,empty], [None,relative,None], [None,relative,normal],
            [None,root,relative], [None,empty,None], [None,empty,root],
            [None,Some(b"/home/\xfe/"),Some(b"/var/cache//")],
            [Some(b"/machine\x80"),Some(b"/home"),root], [None,Some(b"/opt//"),relative],
        ] {
            GETENV.with_borrow_mut(|slot|*slot=(values.map(|s|s.map(|b|OsString::from_vec(b.to_vec()))),vec![]));
            let (tag,bytes,limit)=match machine_location(mac) {
                Ok((path,limit))=>(0,path.into_os_string().into_vec(),limit),
                Err(Failure::Internal(s))=>(4,s.into_bytes(),0),
                Err(e)=>panic!("{e:?}"),
            };
            let requests=GETENV.with_borrow(|(_,log)|log.clone());
            println!("{}",json!({"store":"root","mac":mac,"values":values,"requests":requests,
                     "status":tag,"bytes":bytes,"limit":limit}));
        }
    }
}
