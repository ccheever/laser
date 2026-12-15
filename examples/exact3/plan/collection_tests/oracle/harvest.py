"""Run the five pinned collection test files with capture.rs and keep every call.

usage: harvest.py WORK EXACT_PLAN_RLIB DEPENDENCY_DIR...

The tests keep their own assertions; a failing one aborts the run. The
two ignored tests are handled apart: the nm link check is replayed by
format/symbols.lsrk, and the damaged-tail allocation test runs alone in
a second process that writes each record as it is made, so its calls are
kept whatever it asserts. Prints JSON: per file the tests, the records
and, for the ignored test, its records and whether it held.
"""
import json
import os
from pathlib import Path
import re
import subprocess
import sys

here = Path(__file__).resolve().parent
root = Path(os.environ['RUST_TREE'])/'plan/tests'
FILES = ('collection', 'served_extended', 'collection_add_id', 'collection_allocation')
WINDOW = 'let (_, allocations) = WATCH.with(|watch| watch.replace((0, 0)));'
# Lead cases, recorded as lead::preflight beside collection.rs's tests:
# encode preflight branches no pinned test reaches, built from the tests'
# own Notes plan. Without them the entry, surface, list-count, name, size
# and empty-pointer checks could be removed from K unnoticed, and each
# early check is paired with a later failure it must precede.
LEAD = '''
fn lead_cases() {
    let (plan, decl) = notes(false);
    let one = std::slice::from_ref(&decl);
    let _ = capture::encode(&plan, &[]);
    let _ = capture::encode(&plan, &[decl.clone(), decl.clone()]);
    let mut p = plan.clone();
    p.snapshot_entry = "snapshot".into();
    let _ = capture::encode(&p, one);
    let mut p = plan.clone();
    p.surface = "terminal".into();
    let _ = capture::encode(&p, one);
    // Each check before the body guard must win over a region the guard refuses.
    let mut far = decl.clone();
    far.region = RegionsId(u32::MAX - 1);
    let far = std::slice::from_ref(&far);
    let _ = capture::encode(&plan, far);
    let mut p = plan.clone();
    p.snapshot_entry = "snapshot".into();
    let _ = capture::encode(&p, far);
    let mut p = plan.clone();
    p.surface = "terminal".into();
    let _ = capture::encode(&p, far);
    let mut d = decl.clone();
    d.name = "n".repeat((1 << 26) + 1);
    let _ = capture::encode(&plan, &[d]);
    for change in 0..3 {
        let mut d = decl.clone();
        match change {
            0 => d.entities = vec![String::new(); ROW_FIELDS + 1],
            1 => d.name = String::new(),
            _ => d.pitch = 0.0,
        }
        let _ = capture::encode(&plan, &[d]);
    }
    let (plan, decl) = notes_with(false, true);
    for pointers in [vec![String::new()], vec![String::new(); ROW_FIELDS + 1], vec!["/a".repeat((1 << 25) + 1)]] {
        for order in [decl.order.clone(), vec![99]] {
            let mut d = decl.clone();
            d.served.as_mut().unwrap().field_pointers = pointers.clone();
            d.order = order;
            let _ = capture::encode(&plan, &[d]);
        }
    }
}
'''


def instrument(group):
    text = (root/f'{group}.rs').read_text()
    ignored = None
    if group == 'collection':
        left, right = text.split('#[path = "support/collection_symbols.rs"]')
        link, rest = right.split('/// Push a record type', 1)
        assert link.count('#[ignore') == link.count('#[test]') == 1
        text = left+'/// Push a record type'+rest
        projected = (root/'collection/projected_order.rs').read_text()
        assert projected.startswith('use super::*;')
        mark = '#[path = "collection/projected_order.rs"]\nmod projected_order;'
        assert text.count(mark) == 1
        text = text.replace(mark, projected.removeprefix('use super::*;'))
    if group == 'collection_allocation':
        # Recording inside the allocation window would count capture's own
        # allocations, so the decode is recorded after it closes.
        head, tail = text.split('#[test]\n#[ignore', 1)
        assert head.count(WINDOW) == 2 and tail.count(WINDOW) == 1 and '#[test]' not in tail
        a, b, c = head.split(WINDOW)
        head = a+WINDOW+b+WINDOW+' capture::record_decode(1,&bytes,Admission::Open,&result);'+c
        tail = tail.replace('CollectionPlan::encode', 'capture::encode')
        tail = tail.replace(WINDOW, WINDOW+' capture::record_decode(1,&input,Admission::Open,&result);')
        text = head+'#[test]\n#[ignore'+tail
        ignored = re.search(r'#\[test\]\n#\[ignore[^\n]*\]\nfn (\w+)\(\)', text).group(1)
    else:
        text = re.sub(r'\bCollectionPlan::(encode|decode|decode_extended|decode_flat|decode_served_extended)\b',
                      r'capture::\1', text)
    text = re.sub(r'\bPlan::(decode_terminal|decode_static|decode_snapshot|decode)\b', r'capture::plan_\1', text)
    names = re.findall(r'#\[test\]\n(?:#\[[^\n]*\]\n)*fn (\w+)\(\) \{', text)
    assert len(names) == text.count('#[test]'), group
    text = re.sub(r'#\[test\]\n(#\[allow\(unused_attributes\)\]\n)?(#\[ignore[^\n]*\]\n)?', '', text)
    main = '\nfn main() {\n'
    if ignored:
        main += (f'    if std::env::args().nth(1).as_deref() == Some("ignored") {{\n'
                 f'        capture::eager("{group}_ignored.bin");\n'
                 f'        capture::start("{group}::{ignored}"); {ignored}();\n'
                 f'        return;\n    }}\n')
    for name in names:
        if name != ignored:
            main += f'    capture::start("{group}::{name}"); {name}();\n'
    if group == 'collection':
        text += LEAD
        main += '    capture::start("lead::preflight"); lead_cases();\n'
    main += f'    capture::finish("{group}.bin");\n}}\n'
    return text+'\n'+(here/'capture.rs').read_text()+main, names, ignored


def main():
    work, rlib, deps = Path(sys.argv[1]), sys.argv[2], sys.argv[3:]
    report = {}
    env = dict(os.environ, CTEST_ORACLE=str(here.parents[1]/'account/oracle'))
    for group in FILES:
        text, names, ignored = instrument(group)
        (work/f'{group}_test.rs').write_text(text)
        subprocess.run([os.environ['PLAN_RUSTC'], '--edition=2021', '-C', 'opt-level=2', '-C', 'panic=abort', '-A', 'dead_code',
                        '-A', 'unused_imports', f'{group}_test.rs', '--extern', 'exact_plan='+rlib,
                        *['-Ldependency='+d for d in deps], '-o', group+'_test'], cwd=work, env=env, check=True)
        out = subprocess.run(['./'+group+'_test'], cwd=work, check=True, stdout=subprocess.PIPE, text=True).stdout
        report[group] = dict(tests=len(names), records=int(out.strip().splitlines()[-1]))
        if ignored:
            p = subprocess.run(['./'+group+'_test', 'ignored'], cwd=work, stdout=subprocess.PIPE,
                               stderr=subprocess.STDOUT, text=True)
            report[group]['ignored'] = dict(test=ignored, exit=p.returncode, output=p.stdout[-400:])
    print(json.dumps(report))


if __name__ == '__main__':
    main()
