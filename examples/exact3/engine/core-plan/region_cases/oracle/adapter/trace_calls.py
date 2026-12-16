"""Test-only probes in disposable Rust bindings, after successful native calls."""
import re

# A test gets its own worker thread. Record each entry once on that thread.
SEEN = '''
    std::thread_local! { static REPORTED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
    REPORTED.with(|seen| if !seen.replace(true) {
        let current = std::thread::current();
        if std::env::var("CP_CASE_TRACE").is_ok_and(|list| list.split(',').any(|name| Some(name)==current.name())) {
            println!("@returned {}", "NAME");
        }
    });
'''
BYPASS = '''
    std::thread_local! { static BYPASS: bool = std::env::var("CP_CASE_SKIP").as_deref()==Ok("NAME"); }
    if BYPASS.with(|b| *b) { return Ok(Default::default()); }
'''


def instrument(path, prefix, owner=False):
    text = path.read_text()
    if owner:
        start = text.index('pub fn r#send(')
        after = text.index('Ok(pair as u32)',start)
        text = text[:after] + SEEN.replace('NAME',prefix) + text[after:]
        before = text.index('let pair = unsafe',start)
        text = text[:before] + BYPASS.replace('NAME',prefix) + text[before:]
    else:
        def record(m):
            name = m[2]
            if not name.startswith(prefix):
                return m[0]
            skip = BYPASS.replace('NAME',name) if name in (
                'ce_one_nan','ce_drive','cp_catalogue_uikit_viewport','cp_native_tables_selection_for_native') else ''
            return m[1] + skip + m[3] + SEEN.replace('NAME',name)
        text, n = re.subn(r'^(pub fn (\w+)\([^\n]*\{\n)([^{}\n]*\n(?:    [^\n]*\n)*?    LaserError::from_status\(st\)\?;\n)',
                          record,text,flags=re.M)
        assert n and '@returned' in text, path
    path.write_text(text)


def probes(work):
    instrument(work/'out/ce.rs','ce_')
    instrument(work/'session_abi/session.rs','CpSession.send',True)
    instrument(work/'catalogue/abi/catalogue.rs','cp_')
