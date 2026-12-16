"""Inject a real stock result after a completed K call in the reference probe only."""
import re

# The same deterministic inputs drive the ordinary comparison, the poisoned
# binding comparison and the control that hides the poison with a Rust result.
# Save state before K only when this entry is selected.
def instrument(code, cases):
    marked = re.findall(r'if (?:skip|bypass)\("(\w+)"\)\{return ', code)
    assert sorted(marked) == sorted(cases), (marked, list(cases))
    for entry, replacement in cases.items():
        marker = re.search(r'if (?:skip|bypass)\("' + entry + r'"\)\{return ', code)
        assert marker, entry
        begin = code.index(';}', marker.end()) + 2
        depth = 1
        for match in re.finditer(r'[{}]', code[begin:]):
            depth += 1 if match[0] == '{' else -1
            if depth == 0:
                end = begin + match.start()
                break
        assert depth == 0
        save, restore = replacement if isinstance(replacement, tuple) else ('()', replacement)
        code = code[:begin] + f"""
        let saved=crate::dt_substitute("{entry}").then(|| {save});
        let actual=(||{{{code[begin:end]}}})();
        if let Some(_saved)=saved {{
            crate::dt_witness("{entry}");
            {restore}
        }} else {{ actual }}
        """ + code[end:]
    assert code.count('fn main(){') == 1
    code = code.replace('fn main(){', '''
static DT_RESTORE:std::sync::OnceLock<String>=std::sync::OnceLock::new();
fn dt_substitute(name:&str)->bool { DT_RESTORE.get().is_some_and(|s|s==name) }
fn dt_witness(name:&str) {
    assert!(DT_ACTIVE.get());
    static ONCE:std::sync::Once=std::sync::Once::new();
    ONCE.call_once(||println!("restored {name}"));
}
fn main(){
    let replacing=std::env::args().nth(2).as_deref()==Some("substitute");
    if replacing {
        std::env::set_var("DT_ALTER_REPLY","1");
        DT_RESTORE.set(std::env::args().nth(1).unwrap()).unwrap();
    }
''')
    # Only the negative control needs the short prefix. Keep all fixed cases.
    code, count = re.subn(r'for i in 0\.\.(1_000_000|1000000(?:usize)?|350000) \{',
                          r'for i in 0..(if replacing {256} else {\1}) {', code)
    assert count == 1
    return code


def check(run, work, entries, info):
    for name in entries:
        data = run(work/'ref', name, 'substitute')
        assert data.splitlines().count(f'restored {name}'.encode()) == 1
    info['rust_substitutions'] = list(entries)
