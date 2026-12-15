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
    #[test]
    fn compare_original() {
        assert_eq!(audit_probe(), include_str!(env!("PORT_ORIGINAL")));
    }
}
''')
    sys.exit(0)

def require(directory, sites):
    missing = sites - {p.name for p in directory.iterdir()}
    if missing:
        raise RuntimeError('adapter skipped K at ' + ', '.join(sorted(missing)))

observed = sorted(p.name for p in hits.iterdir())
(work/'observed.txt').write_text(''.join(site+'\n' for site in observed))
expected = set(manifest.read_text().splitlines())
assert expected
require(hits, expected)
assert set(observed) == expected, 'unregistered sites: ' + str(set(observed)-expected)
# Re-run an actual integration witness for each site with an early return
# immediately before the FFI call. Even an unchanged answer must fail require().
results = {}
for site in observed:
    exe, cwd, test = (hits/site).read_text().splitlines()
    with tempfile.TemporaryDirectory(dir=work) as scratch:
        directory = Path(scratch)
        env = dict(os.environ, PORT_HITS=scratch, PORT_SKIP=site)
        run = subprocess.run([exe,'--exact',test], cwd=cwd, env=env,
                             stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=20)
        assert (directory/'skipped').exists(), (site, test)
        try:
            require(directory, {site})
        except RuntimeError:
            results[site] = 'refused'
        else:
            raise AssertionError('undetected bypass: '+site)
print(len(results), 'adapter call sites reached and early returns refused')
(work/'trace.json').write_text(json.dumps(results,indent=2)+'\n')
