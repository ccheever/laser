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
    # These calls lacked independent value witnesses in the audit. Poison
    # successful results after the call, preserving the ABI success status.
    changed = {
        'canvas_default_frame':'{ out_ret.mounted = 1.; out_ret }',
        'canvas_image_resume':'4',
        'canvas_causes_with':'0',
        'canvas_length_px':'-33.0',
        'canvas_align_fraction':'-33.0',
        'canvas_baseline_shift':'-33.0',
        'canvas_writer_info':'out_ret ^ 1',
        'canvas_seal_before':'false',
        'vector_decode_runtime':'5',
        'vector_geometry_text':'0',
        'vector_template':'0',
        'vector_length':'0',
        'vector_template_error':'0',
    }
    for n in ('causes_has','causes_is_empty','composite_clips_extent','draw_image',
              'draw_request','measure','path_snapshot','pattern_matrix','same_object',
              'draws_text','rectangle'):
        changed['canvas_'+n]='!out_ret'
    for n in ('alpha','causes_names','error','image_key','malformed','matrix',
              'opcode','path_append','path_error','repetition','text_at','opposite'):
        changed['canvas_'+n]='Default::default()'
    fault = 'Err(LaserError::ContractViolation)'
    start = body.index('{') + 1
    if name in changed:
        replacement = '    if super::skip(trace_site) { return Ok(' + changed[name] + '); }'
        body = body.replace('    Ok(out_ret)', replacement + '\n    Ok(out_ret)')
        fault = None
    guard = '    if super::skip(trace_site) { return ' + fault + '; }' if fault else ''
    body = body[:start] + '''
    let trace_site = ("''' + name + '''", std::panic::Location::caller());
''' + guard + '''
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
mod port_contract {
    use crate as subject;
    use super::*;
    include!(env!("PORT_CASES"));
    fn check(group: usize) {
        let expected=include_str!(env!("PORT_ANSWERS")).lines().nth(group).unwrap();
        assert_eq!(observations(group), expected);
    }
    #[test]
    fn template_roundtrip() { check(0); }
    #[test]
    fn four_gib() { check(1); }
    use std::collections::BTreeMap;
    include!(env!("PORT_LINE"));
    #[test]
    fn line_and_public_numbers() {
        for v in [1.25, -0., -2.5, 37., 8.75] {
            assert_eq!(number_text(v), v.to_string());
        }
        let mut coords=Strings::default();
        for (key,value) in line_input() { coords.insert(key as u32,value); }
        coords.table.index(true);
        let line=shape(NodeType::SvgLine,&coords,&Table::default()).unwrap();
        assert_eq!(format!("{line:?}"),include_str!(env!("PORT_LINE_ORIGINAL")));
    }
}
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
    for exe, cwd, test in sorted(cases, key=lambda w: (supplemental(w[2]), 'four_gib' in w[2], 'port_contract::' in w[2], w[2], w[0])):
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
            source = 'supplemental' if supplemental(test) else ('contract' if 'port_contract::' in test else 'original')
            return dict(test=test, source=source, exit_code=run.returncode)
    raise RuntimeError(f'UNDETECTED BYPASS at {site}: all reached tests passed {tried}')

results = {site: rejected(site) for site in observed}
extra = sum(item['source']=='supplemental' for item in results.values())
print(len(results), 'adapter bypasses failed tests,', extra, 'required supplemental tests')
(work/'trace.json').write_text(json.dumps(results,indent=2)+'\n')
