"""Put the bypass control in a scratch copy of every generated K entry."""
from pathlib import Path
import re,sys
bindings=Path(sys.argv[1]).read_text()
entries=re.compile(r'^pub fn (\w+)\(.*\) -> Result<.*?, LaserError> \{$', re.M)
def probe(m):
    name=m[1]
    return m[0]+'''
    static BYPASS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *BYPASS.get_or_init(|| {
        if std::env::var_os("PORT_OBSERVE").is_some() { eprintln!("entered '''+name+'''"); }
        std::env::var_os("PORT_SKIP_K").is_some() ||
            std::env::var("PORT_SKIP_ENTRY").as_deref() == Ok("'''+name+'''")
    }) {
        eprintln!("skipped '''+name+'''");
        if std::env::var_os("PORT_PROBE_ABORT").is_some() { std::process::exit(87); }
        if std::env::var_os("PORT_STOP_AT_ENTRY").is_some() {
            panic!("K entry disabled by port test");
        }
        return Ok(Default::default());
    }'''
checked,n=entries.subn(probe,bindings)
assert n and n==bindings.count('LaserError::from_status(st)?;'),n
print(checked)
