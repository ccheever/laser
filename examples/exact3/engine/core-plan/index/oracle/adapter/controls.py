"""Compile all bypasses in one private probe, select one per execution."""
from pathlib import Path
import re
import shutil
import subprocess

from check import RUST, WORK, run, evidence
from adapter.overlay import bridge
from adapter.ownership import ENTRY, substitutions


def instrument(source):
    names = []
    def replace(match):
        name, output = match.groups()
        if name in names:
            name = 'preview_' + name
        names.append(name)
        if not output:
            value = '()'
        elif output.startswith('Result<'):
            value = 'Err(IndexError::CapacityOverflow)'
        elif output.startswith('Option<'):
            value = 'None'
        elif output.startswith('HeightPreview'):
            value = 'HeightPreview { index: self, handle: 0 }'
        elif name == 'fmt':
            value = 'Ok(())'
        elif output.startswith('Rc<'):
            value = 'Rc::from([])'
        else:
            value = 'Default::default()'
        return match[0] + f'\n        if crate::skip("{name}") {{ return {value}; }}'

    result = ENTRY.sub(replace, source)
    assert len(names) == len(set(names)) == len(re.findall(r'^    pub.*?fn ', source, re.M)) + 2
    return result, names


def probes():
    directory = WORK/'adapter'
    directory.mkdir()
    for file in ('sequences.rs', 'observer.rs', 'vectors.tsv'):
        shutil.copyfile(Path('oracle')/file, WORK/file)
    published = bridge()
    rejected = substitutions(published, RUST)
    (directory/'index.rs').write_text(published)
    sequences = WORK/'sequences.rs'
    compare = 'assert_eq!(b.order(), a.order(), "{id}");'
    original = sequences.read_text()
    assert original.count(compare)==1
    sequences.write_text(original.replace(compare, compare + """
            for (k, r) in b.order().iter().zip(a.order().iter()) {
                assert!(Rc::ptr_eq(k, r), "{id}");
            }"""))
    def compile_flags(checked):
        return ('env', f'OUT_DIR={WORK}/loans', f'CP_INDEX_CHECKS={checked}',
                'rustc', '--cfg', 'test', '--edition=2024', '-Adead_code', '-Lnative=loans',
                '-lstatic=cpindex', f'-Coverflow-checks={checked}')

    shutil.copyfile('index/oracle/observer_limits.rs', WORK/'observer_limits.rs')
    for checked, debug in [('on','off'), ('off','on')]:
        run(2, *compile_flags(checked), f'-Cdebug-assertions={debug}', 'observer_limits.rs', '-o', 'limits')
        report = run(2, './limits')
        n, = re.findall(r'^matched observer limits (\d+)$', report, re.M)
        assert int(n)>0
        evidence['rungs']['2'][-1].update(overflow_checks=checked,debug_assertions=debug,
                                         observer_comparisons=int(n))
    flags = compile_flags('on')
    for name, label in [('ties','signed zero ties'), ('identities','pointer checks'), ('floats','float observations')]:
        shutil.copyfile(Path('index/oracle')/(name+'.rs'), WORK/(name+'.rs'))
        run(2, *flags, '-O', name+'.rs', '-o', name)
        report = run(2, './'+name)
        count, = re.findall(r'^(\d+) '+label+'$', report, re.M)
        assert int(count)>0
        evidence['rungs']['2'][-1][label.replace(' ','_')]=int(count)
    run(2, *flags, '-Copt-level=2', Path('index/oracle/views.rs').resolve(), '-o', 'views')
    report = run(2, './views')
    samples, = re.findall(r'^(\d+) loan cases (\d+) invalid UTF-8 (\d+) short outputs$', report, re.M)
    iterations, invalid, short = map(int, samples)
    assert iterations >= 1000000 and invalid and short
    evidence['rungs']['2'][-1].update(iterations_per_key_reader=iterations, invalid_utf8=invalid,
        short_outputs=short, seed='7dec2f3bb03572aa')
    run(2, *flags, '-Copt-level=2', 'sequences.rs', '-o', 'sequences')
    text = run(2, './sequences')
    record, = re.findall(r'^(\d+) index calls (\d+) refusals (\d+) rollback requests$', text, re.M)
    calls, failures, retries = map(int,record)
    assert calls >= 1000000 and failures and retries
    evidence['rungs']['2'][-1].update(calls=calls, refusals=failures, rollbacks=retries,
                                       seed='4914d6d3cc1ef891')
    source, names = instrument(published)
    assert names == rejected
    evidence['rungs']['2'].append(dict(command='adapter.ownership.substitutions',
        mutation='stock body after K (source gate)', tried=len(names), entries=rejected,
        refused=len(rejected)))
    (directory/'index.rs').write_text(source)
    probe = Path('oracle/anchor_probe.rs').read_text().replace('fn main() {', 'fn main() {\n    extra_calls();')
    probe += Path('index/oracle/adapter/probe.rs').read_text()
    probe += '''
fn skip(name: &str) -> bool {
    if std::env::args().nth(1).as_deref() != Some(name) {
        return false;
    }
    eprintln!("skipped {name}");
    true
}
'''
    (WORK/'probe.rs').write_text(probe)
    run(2, *flags, 'probe.rs', '-o', 'probe')
    text = run(2, './probe')
    counts = {name:int(n) for n,name in re.findall(r'^(\d+) (.*) matched$', text, re.M)}
    assert len(counts)==7 and min(counts.values())>0, counts
    evidence['rungs']['2'][-1].update(counts=counts)
    missed = []
    for name in names:
        proc = subprocess.run(['./probe',name], cwd=WORK, text=True, capture_output=True)
        if not proc.returncode or f'skipped {name}' not in proc.stderr or 'panicked' not in proc.stderr:
            missed.append(name)
    evidence['rungs']['2'].append(dict(command='./probe <entry>', mutation='adapter early return',
                                        tried=len(names), entries=names, accepted=missed,
                                        refused=len(names)-len(missed)))
    if missed:
        raise ValueError(f'unobserved adapter bypasses {missed}')
