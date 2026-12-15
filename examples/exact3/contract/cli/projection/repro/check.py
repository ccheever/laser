"""Check the two fixtures against the unmodified Rust test helper."""
import os, shutil, subprocess
from pathlib import Path

work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'cli-projection/repro'
work.mkdir(exist_ok=True,parents=True)
shutil.copy(Path(__file__).with_name('stack.lsrk'),work)
tree=Path(os.environ['RUST_TREE']) if 'RUST_TREE' in os.environ else Path(os.environ['LANE_ROOT'])/'rust'
code=(tree/'contract/cli/tests/it/stack_depth.rs').read_text()
(work/'check.rs').write_text(code[code.index('fn nested_branch_source'):code.index('fn nested_button_source')]+'''
include!("abi/stack.rs");
fn main() {
    for depth in [254,255] {
        let expected=nested_branch_source(depth,"when",true);
        let n=expected.len();
        let mut out=vec![0;n];
        assert_eq!(ffi::cli_repro_whens(depth as u32,&mut out[..n-1]),Ok(-1));
        assert_eq!(ffi::cli_repro_whens(depth as u32,&mut out),Ok(n as i64));
        assert_eq!(out,expected.as_bytes());
        println!("{depth} branches, {n} bytes");
    }
    assert_eq!(ffi::cli_repro_whens(256,&mut []),Ok(-2));
}
''')
for cmd in ([os.environ['LASER'],'build','stack.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libstack.a'],
            ['rustc','--edition=2024','-O','check.rs','-Lnative=.','-lstatic=stack'],['./check']):
    subprocess.run(cmd,cwd=work,check=True)
