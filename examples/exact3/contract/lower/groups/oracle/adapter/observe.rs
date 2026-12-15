// Only installed in the extra differential fixture build.
pub(crate) fn observed(name:&str,value:&impl std::fmt::Debug){
    use std::io::Write;
    use sha2::{Digest,Sha256};
    let path=std::env::var("GROUP_SEMANTIC").unwrap();
    let mut file=std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
    let mut hash=Sha256::new();
    hash.update(format!("{value:?}").as_bytes());
    let digest=format!("{:x}",hash.finalize());
    let line=format!("{name} {digest}\n");
    file.write_all(line.as_bytes()).unwrap();
}
