// The web API passes typed Rust values. Retain the K wire answer until a
// Rust caller requests that type, including the publisher's mutable 404 view.
use crate::web_k as k;
use exact_diag::{Diagnostic,Range};

// The generated bindings check each slice separately, in elements.
pub(crate) fn capacity(count:usize) -> usize {
    count.min(u32::MAX as usize)
}

pub(crate) fn decode(bytes:&[u8]) -> Diagnostic {
    serde_json::from_slice(bytes).expect("diagnostic returned by K")
}

pub(crate) fn issue(kind:u32, message:&str, fix:&str) -> Vec<u8> {
    let mut bytes=vec![0;capacity(1024+6*(message.len()+fix.len()))];
    let n=k::web_census_issue(kind,message.as_bytes(),fix.as_bytes(),&mut bytes).unwrap();
    bytes.truncate(usize::try_from(n).unwrap());
    bytes
}

pub(crate) fn update(bytes:Vec<u8>, actual:Option<&str>, range:Option<&Range>, hint:bool) -> Vec<u8> {
    fields(bytes,actual,range,hint,3)
}

pub(crate) fn fields(mut bytes:Vec<u8>, actual:Option<&str>, range:Option<&Range>, hint:bool, steps:u32) -> Vec<u8> {
    let location=range.map(|r| serde_json::to_vec(r).unwrap()).unwrap_or_default();
    let arg=actual.unwrap_or_default().as_bytes();
    let mut value=vec![0;capacity(512+arg.len()*6+location.len())];
    for step in 0..steps {
        let result=k::web_census_change(step,arg,actual.is_some(),&location,hint,&mut value).unwrap();
        assert!(result>=0);
        if result==0 { continue; }
        let payload=&value[..result as u32 as usize];
        let mut size=capacity(bytes.len()+payload.len()+256);
        loop {
            let mut nodes=vec![0;capacity(size*2)];
            let mut pool=vec![0;size];
            let mut output=vec![0;size];
            let n=k::web_census_apply((result>>32) as u32,&bytes,payload,&mut nodes,&mut pool,&mut output).unwrap();
            if n==u64::MAX {
                let next=capacity(size*2);
                assert!(next>size,"diagnostic exceeds the single-slice transport");
                size=next;
                continue;
            }
            assert!(n>0 && n<=output.len() as u64,"rejected diagnostic field {step}: {n}");
            output.truncate(n as usize);
            bytes=output;
            break;
        }
    }
    bytes
}
