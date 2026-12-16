"""A selected change in each K reply must reach the caller, even after a real K call."""
import json
import re


def once(src, old, new):
    assert src.count(old) == 1, old
    return src.replace(old, new)


def apple(w, oracle, name, tag):
    # Change one byte of the success display while preserving its UTF-8 and length.
    typed = (w / f'typed_{name}.rs').read_text()
    marker = 'let mut r = Reader(&buf[..usize::try_from(n).unwrap()]);'
    change = '''
        if buf[0] == TAG {
            let p = 8 + u32::from_le_bytes(buf[4..8].try_into().unwrap()) as usize;
            assert!(p < n as usize && buf[p].is_ascii());
            buf[p] ^= 1;
        }
    '''.replace('TAG', str(tag))
    (w / 'probe_adapter.rs').write_text(once(typed, marker, change + marker))
    driver = (oracle / f'{name}_cases.rs').read_text()
    driver = once(driver, f'include!("typed_{name}.rs");', 'include!("probe_adapter.rs");')
    driver = once(driver, 'assert_eq!(stock, actual, "case {i}");', '''
        if cfg!(bypass) { std::hint::black_box(&actual); }
        let observed = if cfg!(bypass) { &stock } else { &actual };
        println!("{}", observed);
    ''')
    driver = once(driver, 'println!("{}", json!([i, stock, ROWS.take()]));', 'ROWS.take();')
    rows = list(map(json.loads, (oracle / f'{name}.jsonl').read_text().splitlines()))
    # Presentation failures return text from the host's admission mapper.
    selected = [i for i, (_, _, steps) in enumerate(rows) if steps[-1][-1][0] == tag]
    return driver, [row[1] for row in rows], selected


def update(run, w, oracle, entry):
    providers = 'use crate::providers as exact_toolchain;\n'
    src = providers + (oracle / 'adapter/update.rs').read_text()
    if entry == 'xcli_catalog_append':
        marker = 'assert_eq!(reply.step as usize, step);'
        src = once(src, marker, marker + ' packet[reply.text as usize + 4] ^= 1;')
    elif entry == 'xcli_provider_commit':
        marker = 'payload = value;'
        src = once(src, marker, marker + ' payload[span[2] as usize] ^= 1;')
    elif entry == 'xcli_update_success':
        marker = 'assert_eq!(op, reply.step as usize);'
        src = once(src, marker, marker + '''
            let p = reply.text as usize + 4;
            assert!(p < n as usize && buf[p].is_ascii());
            buf[p] ^= 1;
        ''')
    else:
        assert entry == 'xcli_update'
        marker = 'let op = r.num();'
        src = once(src, marker, marker + ' let op = match op { 5 => 6, 6 => 5, _ => op };')
    (w / 'probe_adapter.rs').write_text(src)
    (w / 'probe_stock.rs').write_text(providers + (run.tree / 'cli/src/ops/update.rs').read_text())
    driver = (oracle / 'update_cases.rs').read_text()
    driver = once(driver, 'mod update;', 'mod probe_stock; #[path="probe_adapter.rs"] mod update;')
    marker = 'let o = update::run(&prepare(mask, mode));'
    driver = once(driver, marker, marker + '''
        let o = if cfg!(bypass) {
            std::hint::black_box(o);
            providers::TRACE.with(|t| t.take());
            probe_stock::run(&prepare(mask, mode))
        } else { o };
    ''')
    expected = list(map(json.loads, (oracle / 'update.jsonl').read_text().splitlines()))
    return driver, expected


def check(run, oracle, w):
    controls = {}
    for name in ('ios', 'macos', 'update'):
        src = (oracle / 'adapter' / (name + '.rs')).read_text()
        entries = re.findall(r'k::(xcli_\w+)\(', src)
        assert entries
        for entry in entries:
            assert entry not in controls
            if name == 'update':
                driver, expected = update(run, w, oracle, entry)
            else:
                assert entry == {'ios':'xcli_ios_build', 'macos':'xcli_macos'}[name]
                family, tag = ('ios', 8) if name == 'ios' else ('mac', 6)
                driver, expected, selected = apple(w, oracle, family, tag)
            if name == 'update':
                selected = [i for i, row in enumerate(expected)
                            if (entry=='xcli_provider_commit' or
                                ('catalog' if entry=='xcli_catalog_append' else 'update') in (row[2] or {})) and
                            (entry == 'xcli_update' or row[3] is not None)]
            assert selected
            path = w / 'probe.rs'
            path.write_text(driver)
            for bypass in (False, True):
                binary = entry + ('_bypass' if bypass else '_changed')
                flags = ['--cfg', 'bypass'] if bypass else []
                run.link(path, binary, '--cfg', 'typed', '-L', '.', '-lstatic=manual', *flags)
                actual = list(map(json.loads, run.run(w / binary).splitlines()))
                assert len(actual) == len(expected)
                changes = [i for i, (a, b) in enumerate(zip(expected, actual)) if a != b]
                if bypass:
                    assert not changes, entry
                    controls[entry]['bypass_refused'] = True
                else:
                    assert changes == selected, (entry, changes, selected)
                    controls[entry] = dict(changes=len(changes), trials=len(actual))
    run.report['adapter_controls'] = controls
    print('Adapter controls', controls, flush=True)
