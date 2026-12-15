"""Skip each generated binding in isolation, requiring a differential failure."""
import re
import subprocess


def instrument(work, oracle, *, all_adapter_calls=False):
    driver = (oracle / 'generate.rs').read_text()
    names = set(re.findall(r'k::(cl_\w+)\(', driver))
    assert names
    if all_adapter_calls:
        called = set()
        for module in (oracle / 'adapter').glob('*.rs'):
            called.update(re.findall(r'cl_ffi::(cl_\w+)', module.read_text()))
        assert called and not called - names, sorted(called - names)
    abi = (work / 'abi/catalog.rs').read_text()
    for name in sorted(names):
        call = '    let st = unsafe { laser_' + name + '('
        assert abi.count(call) == 1, name
        abi = abi.replace(call, f'''    if super::bypass("{name}") {{
        return Ok(Default::default());
    }}
{call}''')
    abi += '''
fn bypass(name: &str) -> bool {
    use std::sync::{Once, OnceLock};
    static ENTRY: OnceLock<Option<String>> = OnceLock::new();
    static PRINT: Once = Once::new();
    if ENTRY.get_or_init(|| std::env::args().nth(1)).as_deref() != Some(name) {
        return false;
    }
    PRINT.call_once(|| eprintln!("bypass {name}"));
    true
}
'''
    (work / 'instrumented.rs').write_text(abi)
    assert driver.count('include!("abi/catalog.rs")') == 1
    (work / 'generate.rs').write_text(driver.replace('include!("abi/catalog.rs")',
                                                     'include!("instrumented.rs")'))
    return sorted(names)


def refusals(work, names):
    for name in names:
        p = subprocess.run([work / 'generate', name], cwd=work, text=True,
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        (work / ('skip_' + name + '.log')).write_text(p.stdout)
        if not (p.returncode and 'bypass ' + name + '\n' in p.stdout and 'panicked at' in p.stdout):
            raise AssertionError((name, p.returncode, p.stdout[-500:]))
    print(len(names), 'binding bypasses refused', flush=True)
    return names
