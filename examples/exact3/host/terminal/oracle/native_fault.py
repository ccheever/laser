"""K test arrays cannot lend an editable record slice. Exercise that ABI too."""
from pathlib import Path
import os
import subprocess

def host_answer(code, directory):
    root=Path(directory)
    src=root/"publisher.lsrk"
    src.write_text(code)
    subprocess.run([os.environ["LASER"],"build",src,"--release","--lean","--emit-abi",root,
                    "--static-lib",root/"libpublisher.a"],check=True,stdout=subprocess.DEVNULL)
    probe=root/"publish.rs"
    probe.write_text('''
#[allow(dead_code)]
mod k { include!("publisher.rs"); }
fn main() {
    let mut rows=[k::TermShown::default();2];
    assert!(k::term_host_publish(&[],9,&[1,3],&[],&mut rows).unwrap());
    assert_eq!((rows[0].node,rows[0].frame,rows[1].node,rows[1].frame),(3,9,1,9));
    assert!(!k::term_host_publish(&[],9,&[1,3],&[],&mut rows[..1]).unwrap());
}
''')
    binary=root/"publish"
    subprocess.run(["rustc","--edition=2021",probe,"-L",root,"-lstatic=publisher","-o",binary],check=True)
    result=subprocess.run([binary],capture_output=True)
    if result.returncode: assert b"panicked" in result.stderr, result
    return result.returncode==0
