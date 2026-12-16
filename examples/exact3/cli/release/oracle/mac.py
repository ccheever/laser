"""Use the original macOS handler with a recording packaging service."""
import json
import shutil
from replay import lit


def compare(run, oracle, w, capture=False):
    src = (run.tree / 'cli/src/ops/release.rs').read_text()
    stock = ''.join(src[src.index(a):src.index(b)] for a, b in [
        ('fn host_unavailable(', '/// `exact setup'),
        ('pub fn signing_unavailable(', 'fn load_host_metadata_for_plan('),
        ('fn check_source_fix(', 'fn build_ios('),
        ('fn build_macos(', '/// Validate a profile')])
    apple = 'cfg!(target_os = "macos")'
    (w / 'stock_mac.rs').write_text(stock.replace('fn build_macos(', 'fn stock_mac(').replace(apple, '(CASE.get()!=0)'))
    adapter = (oracle / 'adapter/build.rs').read_text().split('fn build_admitted(')[0]
    adapter += (oracle / 'adapter/macos.rs').read_text().replace(apple, '(CASE.get()!=0)')
    marker = 'let op = r.num();'
    hook = '''ROWS.with_borrow_mut(|rows| rows.push(json!([
        info, tag, profile.as_str(), sign_identity.unwrap_or_default(), notary.unwrap_or_default(),
        std::str::from_utf8(&product).unwrap(), r.0
    ])));
    '''
    assert adapter.count(marker) == 1
    (w / 'typed_mac.rs').write_text(adapter.replace(marker, hook + marker))
    shutil.copy(oracle / 'mac_cases.rs', w)
    run.link(w / 'mac_cases.rs', 'mac_cases', '-L', '.', '-lstatic=manual', crates=('exact_toolchain_api',))
    output = run.run(w / 'mac_cases')
    if capture:
        (oracle / 'mac.jsonl').write_text(output)
    assert (oracle / 'mac.jsonl').read_bytes() == output.encode()
    cases = list(map(json.loads, output.splitlines()))
    assert all(rows for _, _, rows in cases)
    run.report['macos'] = dict(cases=len(cases), steps=sum(len(rows) for _, _, rows in cases))
    print('macOS', run.report['macos'], flush=True)


def replay(oracle):
    tests = [(oracle / 'mac_vectors.lsrk').read_text()]
    seen = set()
    for index, _, steps in map(json.loads, (oracle / 'mac.jsonl').read_text().splitlines()):
        for j, row in enumerate(steps):
            fields = [bytes(row[0]), *(s.encode() for s in row[1:6]), bytes(row[-1])]
            args = ','.join(key + ': ' + lit(raw) for key, raw in zip(
                'flags tag profile identity notary product expected'.split(), fields))
            if args in seen:
                continue
            seen.add(args)
            tests.append(f'pub fn test_xcli_mac_{index}_{j}() -> bool:\n\tfacets fuel\n\treturn xcli_mac_test({args})')
    return '\n'.join(tests) + '\n'
