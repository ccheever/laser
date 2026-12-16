"""Compare ordered provider calls and outcomes before keeping K input loans."""
import json
import shutil
from pathlib import Path
from replay import lit


def compare(run, oracle, w, capture=False):
    src = (run.tree / 'cli/src/ops/release.rs').read_text()
    stock = src[src.index('pub fn signing_unavailable('):src.index('fn load_host_metadata_for_plan(')]
    stock += src[src.index('fn check_source_fix('):src.index('fn profile_refusal(')]
    apple = 'cfg!(target_os = "macos")'
    (w / 'stock_ios.rs').write_text(stock.replace('fn build_ios(', 'fn stock_ios(').replace(apple, 'APPLE.get()'))
    adapter = (oracle / 'adapter/ios.rs').read_text().replace(apple, 'APPLE.get()')
    marker = 'let op = r.num();'
    assert adapter.count(marker) == 1
    hook = '''ROWS.with_borrow_mut(|rows| rows.push(json!([
        info, name, profile.as_str(), dir.unwrap_or_default(), code, message,
        std::str::from_utf8(&classification).unwrap(), std::str::from_utf8(&product).unwrap(),
        error.is_some(), r.0
    ])));
    '''
    (w / 'typed_ios.rs').write_text(adapter.replace(marker, hook + marker))
    shutil.copy(oracle / 'ios_cases.rs', w)
    run.link(w / 'ios_cases.rs', 'ios_cases', '-L', '.', '-lstatic=manual',
             crates=('exact_toolchain_api', 'exact_apple_stamp'))
    output = run.run(w / 'ios_cases')
    if capture:
        (oracle / 'ios.jsonl').write_text(output)
    assert (oracle / 'ios.jsonl').read_bytes() == output.encode()
    cases = list(map(json.loads, output.splitlines()))
    assert all(rows for _, _, rows in cases)
    run.report['ios'] = dict(cases=len(cases), steps=sum(len(rows) for _, _, rows in cases))
    print('iOS', run.report['ios'], flush=True)


def replay(oracle):
    tests = [(oracle / 'ios_vectors.lsrk').read_text()]
    seen = set()
    for index, _, steps in map(json.loads, (oracle / 'ios.jsonl').read_text().splitlines()):
        for j, row in enumerate(steps):
            fields = [bytes(row[0]), *(s.encode() for s in row[1:8]), bytes(row[-1])]
            args = ','.join(key + ': ' + lit(raw) for key, raw in zip(
                'flags sdk profile dir code msg doc product expected'.split(), fields))
            args += ',failed: ' + str(row[-2]).lower()
            if args in seen:
                continue
            seen.add(args)
            tests.append(f'pub fn test_xcli_ios_{index}_{j}() -> bool:\n\tfacets fuel\n\treturn xcli_ios_test({args})')
    return '\n'.join(tests) + '\n'
