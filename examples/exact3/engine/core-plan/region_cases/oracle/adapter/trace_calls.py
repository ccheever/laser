"""Instrument only the disposable bindings. Count successful K returns."""
import json
from pathlib import Path
import re

# The normal Cargo run and the fault run use the same executable. Record a
# return once per test thread, after every status check. Keep diagnostic
# output out of unrelated allocation tests.
# Reading a nonempty environment variable allocates. Filter by borrowed
# thread name first, including on the first call in a measured interval.
FILTER = """
std::thread_local! {
    static REGION_CASE: bool = std::thread::current().name()
        .is_some_and(|name| CASES.contains(&name));
}
"""

SEEN = '''
    std::thread_local! { static REPORTED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
    REPORTED.with(|seen| if !seen.replace(true) && REGION_CASE.with(|selected| *selected) {
        let current = std::thread::current();
        if std::env::var("CP_CASE_TRACE").is_ok_and(|list| list.split(',').any(|name| Some(name)==current.name())) {
            println!("@returned {}", "NAME");
        }
    });
'''
BYPASS = '''
    std::thread_local! { static BYPASS: bool = REGION_CASE.with(|selected| *selected) && std::env::var("CP_CASE_SKIP").as_deref()==Ok("NAME"); }
    if BYPASS.with(|b| *b) {
        eprintln!("@skipped NAME");
        return RESPONSE;
    }
'''
# This challenge runs after the real FFI return, with its receipt intact.
AFTER = '''
    std::thread_local! { static INJECT: bool = REGION_CASE.with(|selected| *selected) && std::env::var("CP_CASE_AFTER").as_deref()==Ok("NAME"); }
    if INJECT.with(|b| *b) {
        eprintln!("@changed NAME");
        return RESPONSE;
    }
'''
# Retain the original semantic faults as well as testing the other
# wrappers with a missing result. A skipped call must leave no receipt.
DEFAULTS = {'ce_one_nan','ce_drive','cp_catalogue_uikit_viewport',
            'cp_native_tables_selection_for_native','CpSession.send'}


def instrument(path, owner=None):
    entries = []
    def record(m):
        header, method, body = m.groups()
        if method.startswith('r#'):
            name = owner+'.'+method[2:]
            check = re.search(r'^        status\(.*\)\?;\n',body,re.M)
            fallback = 'Err(Error::Bounds)'
        else:
            name = (owner+'.' if owner else '')+method
            check = re.search(r'^    LaserError::from_status\(st\)\?;\n',body,re.M)
            fallback = 'Err(LaserError::ContractViolation)'
        assert check, method
        entries.append(name)
        response = 'Ok(Default::default())' if name in DEFAULTS else fallback
        skip = BYPASS.replace('NAME',name).replace('RESPONSE',response)
        # send returns a zero status on success and also writes a message.
        # Replacing just the status with zero would be a no-op after K ran.
        poison = 'Ok((pair as u32) ^ 1)' if name=='CpSession.send' else response
        changed = AFTER.replace('NAME',name).replace('RESPONSE',poison)
        return header+skip+body[:check.end()]+SEEN.replace('NAME',name)+changed+body[check.end():]
    binding = r'^((?:    )?pub fn ((?!(?:new|create|destroy|from_status)\()(?:r#)?\w+)\([^\n]*\) -> Result<[^\n,]+, (?:LaserError|Error)> \{\n)((?:    [^\n]*\n|\n)*?)(?=^(?:    )?\})'
    # Exclude generated lifecycle methods and the conversion of a raw status.
    text = re.sub(binding,record,path.read_text(),flags=re.M)
    assert entries and len(set(entries))==len(entries), path
    cases = json.loads((Path(__file__).resolve().parents[1]/'cases.json').read_text())
    names = [('tests::' if key.startswith('unit::') else '')+key.split('::',1)[1] for key in cases]
    for module in ('ffi','host') if owner else ('ffi',):
        head = 'pub mod '+module+' {'
        assert text.count(head)==1
        text = text.replace(head,head+FILTER.replace('CASES',json.dumps(names)))
    path.write_text(text)
    return entries


def probes(work):
    names = []
    for file,owner in [('out/ce',None),('out/redirect',None),('catalogue/abi/catalogue',None),
                       ('session_abi/session','CpSession'), ('abi/idx','CpSizeIndex'),
                       ('timer_abi/timer','CpTimerStore'), ('live_abi/live','CpLiveStore')]:
        names.extend(instrument(work/(file+'.rs'),owner))
    assert DEFAULTS.issubset(names)
    return names
