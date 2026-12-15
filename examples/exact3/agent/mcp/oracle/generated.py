"""Compile the pinned and overlaid crates under distinct names in scratch."""
import os

def entry(source):
    # Keep both CLI bodies. Supply argv in memory and capture writes, since
    # spawning a fresh process for each argv would dominate this comparison.
    s=source[source.index("use "):]
    marker='std::env::args().skip(1).collect()'
    assert s.count(marker)==1
    s=s.replace('fn main() -> ExitCode {','fn body(input: Vec<String>) -> ExitCode {')
    s=s.replace(marker,'input').replace('std::io::stdin().lock()', 'std::io::empty()').replace('io::stdin().lock()', 'io::empty()')
    s=s.replace('let stdin = std::io::stdin();', '').replace('stdin.lock()', 'std::io::empty()')
    s=s.replace('let mut stdout = std::io::stdout().lock();','')
    return '''
use super::exact_agent_mcp;
thread_local! {
    static OUTPUT: std::cell::RefCell<Vec<u8>> = std::cell::RefCell::default();
    static ERROR: std::cell::RefCell<Vec<u8>> = std::cell::RefCell::default();
}
macro_rules! writeln {
    ($out:expr, $($args:tt)*) => { OUTPUT.with(|b| std::writeln!(&mut *b.borrow_mut(), $($args)*)) }
}
macro_rules! eprintln {
    ($($args:tt)*) => { ERROR.with(|b| std::writeln!(&mut *b.borrow_mut(), $($args)*)).unwrap() }
}
pub fn capture_args(args: Vec<String>) -> (u8,Vec<u8>,Vec<u8>) {
    let status=body(args);
    let code=(0..=2).find(|&n| ExitCode::from(n)==status).unwrap();
    (code,OUTPUT.with(|b| b.take()),ERROR.with(|b| b.take()))
}
'''+s

def compare(run,root,rust,work,libs,deps,version):
    oracle=root/'oracle'
    os.environ['CARGO_PKG_VERSION']=version
    os.environ['ORACLE']=str(oracle)
    common=['rustc','--edition=2021','-C','opt-level=2','-L','dependency='+str(deps)]
    for name in ['contract','serde','serde_json','exact_operation']:
        common+=['--extern',name+'='+libs[name]]
    try:
        links=[]
        for name,tree in [('reference',rust),('ported',work/'overlay')]:
            src=tree/'agent/mcp/src'
            (work/(name+'_cli.rs')).write_text(entry((src/'bin/exact_agent_mcp.rs').read_text()))
            main=src/'lib.rs'
            if name=='ported':
                # Strip API-only derives in this build. Any accidental use for
                # the responses or host requests must now fail to compile.
                code=main.read_text().replace('use serde::Serialize;', '').replace(', Serialize)]', ')]')
                assert 'Serialize' not in code and 'Deserialize' not in code
                main=src/'without_derives.rs'
                main.write_text(code)
            lib=work/f'lib{name}.rlib'
            run(2,*common,'--crate-type=rlib','--crate-name',name,main,'-o',lib)
            links+=['--extern',name+'='+str(lib)]
        run(2,*common,*links,oracle/'generated.rs','-L',work,'-lstatic=mcp','-o',work/'generated')
        return run(2,work/'generated',cwd=work/'empty')
    finally:
        del os.environ['CARGO_PKG_VERSION'],os.environ['ORACLE']
