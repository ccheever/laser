use reference::Unread;
use std::path::Path;
fn read(path:&Path,root:&Path)->Result<Vec<u8>,Unread>{
    let answer=reference::read(path,root);
    let (status,n)=match &answer{
        Ok(x)=>(0,x.len()),Err(Unread::Missing(_))=>(1,0),Err(Unread::Leaves)=>(2,0),Err(Unread::Failed(_))=>(3,0)
    };
    let lstat=path.symlink_metadata().is_err();
    let open=std::fs::File::open(path).is_err();
    let resolved=path.canonicalize().unwrap_or_default();
    let suffix=resolved.strip_prefix(root.parent().unwrap().canonicalize().unwrap()).unwrap_or(&resolved);
    println!("confined\t{lstat}\t{open}\t{}\t{status}\t{n}",hex(&format!("/{}",suffix.display())));
    answer
}
fn hex(s:&str)->String{s.as_bytes().iter().map(|b|format!("{b:02x}")).collect()}
mod reference;
