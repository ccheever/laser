"""Generate a test-only observer at the native ABI, below the Rust facade."""
from pathlib import Path
import re

def instrument(work):
    source=(work/'abi/loc.rs').read_text()
    names=[]
    def overload(m):
        name=m['name']
        names.append(name)
        # A negative run returns from this binding before entering K. A
        # successful witness is possible only after the real ABI status.
        body=m.group()
        before='''    static SKIP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *SKIP.get_or_init(|| std::env::var("LOC_SKIP").as_deref()==Ok("NAME")) {
        loc_observe("skip-NAME");
        return Err(LaserError::ContractViolation)
    }
'''
        after='''    static TRACE: std::sync::Once = std::sync::Once::new();
    TRACE.call_once(||loc_observe("NAME"));
    static SUBSTITUTE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *SUBSTITUTE.get_or_init(|| std::env::var("LOC_STOCK_ENTRY").as_deref()==Ok("NAME")) {
        // Negative control. K ran, but discard the answer. Re-run this
        // exact witness with the unmodified stock executable and return
        // its process result. A successful native trace alone is insufficient.
        let status=std::process::Command::new(std::env::var_os("LOC_STOCK_BIN").unwrap())
            .args(std::env::args_os().skip(1)).status().unwrap();
        std::process::exit(status.code().unwrap_or(1));
    }
    static RETURN: std::sync::Once = std::sync::Once::new();
    RETURN.call_once(||loc_observe("return-NAME"));
'''
        assert body.count('    let st = unsafe { laser_'+name+'(')==1,name
        assert body.count('    LaserError::from_status(st)?;\n')==1,name
        return body.replace('    let st = unsafe {',before.replace('NAME',name)+'    let st = unsafe {').replace('    LaserError::from_status(st)?;\n','    LaserError::from_status(st)?;\n'+after.replace('NAME',name))
    staged=re.sub(r'(?ms)^pub fn (?P<name>cli_\w+)\([^\n]*\) -> Result<[^\n]* \{\n.*?^\}',overload,source)
    assert names
    pos=staged.index('pub mod ffi {')+len('pub mod ffi {')
    support='''
fn loc_observe(name:&str) {
    if let Some(root)=std::env::var_os("LOC_TRACE") {
        std::fs::write(std::path::PathBuf::from(root).join(name),b"").unwrap();
    }
}
'''
    (work/'loc_observed.rs').write_text(staged[:pos]+support+staged[pos:])

def diagnostic_faults(source):
    """Inject faults in a returned payload, after a successful native call."""
    needle='errors[r[1] as usize].id.clone()'
    assert source.count(needle)==1
    replacement='''{
                let mut id=errors[r[1] as usize].id.clone();
                if std::env::var("LOC_DIAGNOSTIC").as_deref()==Ok("changed-id") {
                    id.push_str("-changed");
                }
                id
            }'''
    source=source.replace(needle,replacement)
    needle='words[..usize::try_from(n).unwrap() * 6]'
    assert source.count(needle)==1
    return source.replace(needle,'''let n=if std::env::var("LOC_DIAGNOSTIC").as_deref()==Ok("omitted") {0} else {n};
    '''+needle)
