// Component tags follow std::path::Component's declaration order.
fn watch_order<'a>(paths: impl Iterator<Item=(&'a Path, Option<&'a Path>)>, unique:bool)->Vec<u32>{
    use std::path::Component::*;
    let mut data=Vec::new();
    let mut ends=vec![0];
    let mut cuts=vec![0];
    let mut tags=Vec::new();
    for (path,target) in paths {
        for part in [Some(path),target] {
            if let Some(p)=part {
                for c in p.components() {
                    tags.push(match c {Prefix(_)=>1,RootDir=>2,CurDir=>3,ParentDir=>4,Normal(_)=>5});
                    data.extend_from_slice(c.as_os_str().as_encoded_bytes());
                    ends.push(data.len().try_into().unwrap());
                }
                tags.push(0);
                ends.push(data.len().try_into().unwrap());
            }
        }
        cuts.push(tags.len().try_into().unwrap());
    }
    let mut ids=vec![0;cuts.len()-1];
    let mut tmp=vec![0;ids.len()];
    let n=fw::cli_fw_order(&data,&ends,&tags,&cuts,unique,&mut ids,&mut tmp).unwrap();
    ids.truncate(n.try_into().unwrap());
    ids
}
fn params_key(source:&str,design:&str)->String {
    let mut dst=vec![0;source.len()+design.len()];
    let n=fw::cli_fw_params_key(source.as_bytes(),design.as_bytes(),&mut dst).unwrap();
    dst.truncate(n.try_into().unwrap());
    String::from_utf8(dst).unwrap()
}
