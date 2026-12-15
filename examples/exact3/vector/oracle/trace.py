"""Instrument scratch bindings only. Require successful K calls at pinned sites."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

crate = sys.argv[2]
work = Path(os.environ['work'])
hits = Path(os.environ['PORT_HITS'])
manifest = Path(__file__).with_name('entries.txt')

def instrument(match):
    name = match[1]
    body = match[0]
    assert 'laser_' + name + '(' in body and body.count('LaserError::from_status(st)?;') == 1
    # A zero size can mean "grow and retry". Use an explicit ABI error
    # outside the sampled value stubs so a skip cannot spin a sizing loop.
    fault = 'Err(LaserError::ContractViolation)'
    if name in ('canvas_causes_has','canvas_seal_before','canvas_repetition',
                'vector_template','vector_length'):
        fault = 'Ok(Default::default())'
    start = body.index('{') + 1
    body = body[:start] + '''
    let trace_site = ("''' + name + '''", std::panic::Location::caller());
    if super::skip(trace_site) { return ''' + fault + '''; }
''' + body[start:]
    return '#[track_caller]\n' + body.replace('    Ok(out_ret)', '    super::hit(trace_site);\n    Ok(out_ret)')

if sys.argv[1] == 'prepare':
    source = Path(sys.argv[3]).read_text()
    source = re.sub(r'^pub fn (' + crate + r'_\w+)\(.*?^}', instrument, source, flags=re.M|re.S)
    (work/'bindings.rs').write_text(source + Path(__file__).with_name('trace.rs').read_text())
    module = 'lower' if crate == 'vector' else 'lib'
    with Path(crate, 'src', module+'.rs').open('a') as out:
        out.write('''
#[cfg(test)]
mod port_probe {
    use super::*;
    use crate as subject;
    include!(env!("PORT_PROBE"));
    use std::collections::BTreeMap;
    include!(env!("PORT_LINE"));
    #[test]
    fn compare_line_coordinates() {
        let mut coords=Strings::default();
        assert_eq!(number_text(-0.0), "-0");
        assert_eq!(number_text(37.0), "37");
        for (k,v) in line_input() {
            coords.insert(k as u32,v);
        }
        coords.table.index(true);
        let line = shape(NodeType::SvgLine, &coords, &Table::default()).unwrap();
        assert_eq!(format!("{line:?}"), include_str!(env!("PORT_LINE_ORIGINAL")));
    }
    #[test]
    fn compare_original() {
        assert_eq!(audit_probe(), include_str!(env!("PORT_ORIGINAL")));
    }
}
''')
    sys.exit(0)

# Track every test that reached each site. Prefer original tests, then try
# supplemental comparisons. A skipped call alone says nothing about a verdict.
observed = sorted(p.name for p in hits.iterdir() if p.is_dir())
(work/'observed.txt').write_text(''.join(site+'\n' for site in observed))
expected = set(manifest.read_text().splitlines())
if not expected or expected != set(observed):
    raise RuntimeError(f'changed K calls: missing {sorted(expected-set(observed))}, '
                       f'additional {sorted(set(observed)-expected)}')

def supplemental(test):
    return 'port_probe::' in test

def rejected(site):
    cases = {tuple(p.read_text().splitlines()) for p in (hits/site).iterdir()}
    tried = []
    for exe, cwd, test in sorted(cases, key=lambda w: (supplemental(w[2]), w[2], w[0])):
        with tempfile.TemporaryDirectory(dir=work) as scratch:
            env = dict(os.environ, PORT_HITS=scratch, PORT_SKIP=site)
            run = subprocess.run([exe, '--exact', test, '--format=pretty'], cwd=cwd,
                                 env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                                 text=True, timeout=120)
            fired = (Path(scratch)/'skipped').exists()
            if not fired:
                raise RuntimeError(f'{site}: {test} did not reach the fault\n{run.stdout[-1000:]}')
            if run.returncode == 0:
                tried.append(test)
                continue
            # A crash, launch failure or harness error cannot count as a kill.
            if f'test {test} ... FAILED' not in run.stdout or 'test result: FAILED' not in run.stdout:
                raise RuntimeError(f'{site}: no failing test\n{run.stdout[-1000:]}')
            source = 'supplemental' if supplemental(test) else 'original'
            return dict(test=test, source=source, exit_code=run.returncode)
    raise RuntimeError(f'UNDETECTED BYPASS at {site}: all reached tests passed {tried}')

results = {site: rejected(site) for site in observed}
extra = sum(item['source']=='supplemental' for item in results.values())
print(len(results), 'adapter bypasses failed tests,', extra, 'required supplemental tests')
(work/'trace.json').write_text(json.dumps(results,indent=2)+'\n')
