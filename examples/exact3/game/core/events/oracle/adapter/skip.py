"""Check that the Rust suites notice an early return from each observed K entry."""
from pathlib import Path
import json
import os
import re
import subprocess
import sys

out = Path(os.environ["TMPDIR"])
here = Path(__file__).resolve().parent
mode = sys.argv[1]
if mode == "bindings":
    source = Path(os.environ["EVENTS_ABI"]).read_text()
    # Only the disposable generated binding changes. The default test run
    # sees no injected failures. Record calls on a second, filtered run.
    def guard(m):
        return m[0] + '''
    if super::events_bypass("''' + m[1] + '''") {
        return Err(LaserError::ContractViolation);
    }
'''
    source, n = re.subn(r'^pub fn (gc_\w+)\(.*?\) -> Result<.*?\{', guard, source, flags=re.M)
    assert n > 0
    (out/"checked.rs").write_text(source+'''
fn events_bypass(name: &str) -> bool {
    use std::io::Write;
    use std::sync::OnceLock;
    static SKIP: OnceLock<Option<String>> = OnceLock::new();
    static LOG: OnceLock<Option<std::sync::Mutex<std::fs::File>>> = OnceLock::new();
    if let Some(log) = LOG.get_or_init(||std::env::var_os("EVENTS_RECORD").map(|path|
        std::sync::Mutex::new(std::fs::OpenOptions::new().append(true).create(true).open(path).unwrap()))) {
        writeln!(log.lock().unwrap(),"{}\\t{}",name,std::thread::current().name().unwrap_or("")).unwrap();
    }
    if SKIP.get_or_init(||std::env::var("EVENTS_SKIP").ok()).as_deref()==Some(name) {
        eprintln!("early return {}",name);
        return true;
    }
    false
}
''')
    sys.exit()

def binaries(name):
    for line in (out/(name+'.log')).read_text().splitlines():
        if not line.startswith('{"reason":"compiler-artifact"'):
            continue
        entry=json.loads(line)
        if entry.get('executable') and entry['profile']['test']:
            yield entry['target']['name'], entry['executable']

def probe(label, exe, filters):
    log=out/(label+'.calls')
    log.unlink(missing_ok=True)
    flags=['--test-threads=1']
    if label.startswith("delivery"): flags.append('--include-ignored')
    ctl=subprocess.run([exe,*flags,*filters],env=dict(os.environ,EVENTS_RECORD=str(log)),
                       stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,check=True)
    assert 'test result: ok.' in ctl.stdout, label
    if not log.exists(): return
    cases={}
    for line in log.read_text().splitlines():
        symbol, test = line.split('\t')
        cases.setdefault(symbol, set()).add(test)
    log.unlink()
    for symbol in sorted(cases):
        if symbol in refused: continue
        for test in sorted(cases[symbol]):
            if f'test {test} ... ok' not in ctl.stdout: continue
            trial=subprocess.run([exe,*flags,'--exact',test],env=dict(os.environ,EVENTS_SKIP=symbol),
                                 stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            if trial.returncode and 'FAILED' in trial.stdout and 'early return '+symbol in trial.stdout:
                refused[symbol]=[label,test]
                break
        observed.add(symbol)

observed=set()
refused={}
for name in ['core','delivery','slots']:
    for target,exe in binaries(name):
        filters={'exact_game_core':['input::tools_tests::'], 'suite':['held::','input::','input_fixes::','input_tags::'],
                 'development':[], 'development_delivery':[]}
        if target in filters:
            probe(name+'-'+target,exe,filters[target] if name!='slots' else ['held::'])
probe('query',str(out/'adapter-queries'),[])
probe('contacts',str(out/'adapter-topics'),['logical_contacts','anchors'])
required=set('gc_input_admit gc_events_kind_write gc_events_kind_is gc_events_rows_read gc_events_rows_write gc_events_rows_admit gc_events_rows_find gc_events_rows_primary gc_events_rows_text gc_events_pending gc_events_validate gc_development_topic_reserved gc_development_capsule_input gc_development_event gc_development_select gc_development_field gc_player_input_pressed_within'.split())
assert required <= observed, required-observed
assert observed == refused.keys(), observed-refused.keys()
(out/'bypass.json').write_text(json.dumps(refused,sort_keys=True,indent=2)+'\n')
print(f'Rejected {len(refused)} adapter early returns')
