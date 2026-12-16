"""Test-only proof of which cases actually enter the installed K ABI."""
import re
import runpy

def names(g):
    config=runpy.run_path(str(g.oracle/"setup.py"))
    return sorted(set(config["ENTRIES"])|set(config["STORAGE"]))

def mark(g,env,log):
    path=g.work/"abi/switch.rs"
    text=path.read_text()
    symbols=set(names(g))
    # Include exports of the shared providers present in this archive.
    for api in (g.c.ROOT/"shared").glob("*_api.lsrk"):
        for name in re.findall(r"^pub fn (ah_\w+)\(",api.read_text(),re.M):
            if "pub fn "+name+"(" in text:
                symbols.add(name)
    assert len(symbols)<=128
    for index,name in enumerate(sorted(symbols)):
        signature=text.index("pub fn "+name+"(")
        start=text.index("LaserError::from_status(st)?;",signature)
        assert start<text.index("\n}",signature),name
        text=text[:start]+f'\ncrate::ah_k::ah_session_note({index},"{name}");\n'+text[start:]
    # Cargo's test harness uses a fresh named thread per case. Bound
    # logging to a single append per symbol and thread, never per row.
    path.write_text(text+'''
fn ah_session_note(index:u32,name:&str) {
    use std::io::Write;
    thread_local!{static SEEN:std::cell::Cell<u128> =const {std::cell::Cell::new(0)};}
    SEEN.with(|seen| {
        let bit=1u128<<index;
        if seen.get() & bit!=0 {return;}
        seen.set(seen.get()|bit);
        if let Some(path)=std::env::var_os("AH_SEEN") {
            let line=format!("{} {}\\n", std::thread::current().name().unwrap_or("-"),name);
            std::fs::OpenOptions::new().append(true).create(true).open(path).unwrap()
                .write_all(line.as_bytes()).unwrap();
        }
    });
}
''')
    log.unlink(missing_ok=True)
    env["AH_SEEN"]=str(log)

def collect(log,tests):
    seen={}
    for row in log.read_text().splitlines():
        case,name=row.rsplit(" ",1)
        seen.setdefault(case,set()).add(name)
    assert set(tests)&set(seen), "no named tests reached K"
    # Count only calls on threads belonging to a passing test.
    reached=set(tests)&set(seen)
    calls=sorted(set().union(*(seen[t] for t in reached)))
    assert "ah_core_engine_boot" in calls
    return dict(called=calls,without_observed_call=sorted(set(tests)-reached),
                per_export={name:sum(name in seen[t] for t in reached) for name in calls})
