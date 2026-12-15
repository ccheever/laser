#[allow(dead_code)]
mod k { include!(env!("BINDINGS")); }

pub fn attach(enabled: bool, text: String) -> Result<String,String> {
    let mut dst=vec![0; text.len()+128];
    let n=k::web_world_wire(enabled.into(),text.as_bytes(),&mut dst).unwrap();
    let fail=n == -5;
    let n=if fail {
        dst.resize(256,0);
        k::web_world_wire_error(&mut dst).unwrap()
    } else { n };
    dst.truncate(n.try_into().unwrap());
    let result=String::from_utf8(dst).unwrap();
    if fail { Err(result) } else { Ok(result) }
}
