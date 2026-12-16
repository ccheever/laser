"""Exercise the direct core-route call which never creates a session."""
from pathlib import Path
import re
import shutil
from suite import HERE, literal

ROUTE = HERE.parent / 'vendor/engine/core-route'


def harvest(run, rust, work, flags):
    source = (rust / 'engine/core-plan/tests/routes.rs').read_text()
    start = source.index('fn a_forged_route_')
    body = source[start:source.index('\n}', start)]
    raw, = re.findall(r'routes.launch\("([^"]+)"\)', body)
    bad, = re.findall(r'\.url = "([^"]+)"', body)
    body = body.replace('    let mut r =', f'''
    let table = wire::Wire::plan(&p).unwrap();
    bytes("plan", &table.0.iter().flat_map(|word| word.to_le_bytes()).collect::<Vec<_>>());
    bytes("launch", b"{raw}");
    bytes("missing", b"{bad}");
    observe(&routes, &value);
    let mut r =''')
    check = '    assert!(routes.router(&routes.value(&r)).is_none());'
    assert body.count(check) == 2
    body = body.replace(check, '    observe(&routes, &routes.value(&r));\n' + check)
    body += '\n    println!("unit\\t{}", routes.router(&Value::Unit).is_some() as u32);\n}\n'
    (work / 'forged.rs').write_text(body)
    original = (ROUTE / 'oracle/main.rs').read_text()
    start = original.index('fn pack(')
    (work / 'pack.rs').write_text(original[start:original.index('\n}', start)+2])
    shutil.copyfile(HERE.parents[1]/'vendor/engine/core-route/oracle/adapter/wire.rs', work/'wire.rs')
    shutil.copyfile(HERE/'route.rs', work/'route.rs')
    run(2, 'rustc', '--edition=2024', *flags, work/'route.rs', '-o', work/'route', cwd=rust)
    return run(2, './route')


def provider():
    # The upstream driver places the invariant ahead of the loop guard.
    loops = {
        'vendor/route/codec': ('h[5]==0','depth<=128','h[5]!=0'),
        'vendor/route/index': ('rtLen(a: todo, h: h)>=2 and h[5]==0','best>=0','rtLen(a: todo, h: h)<2 or h[5]!=0'),
        'vendor/route/table': ('h[5]==0','row>=0','h[5]!=0'),
    }
    parts = []
    for name in (ROUTE/'order').read_text().split():
        src = (ROUTE/(name+'.lsrk')).read_text()
        if name in loops:
            guard, bound, stop = loops[name]
            old = f'while {guard}:\n    invariant {bound}'
            assert src.count(old)==1
            src = src.replace(old, f'while true:\n    invariant {bound}\n    if {stop}: break')
        if name.startswith('vendor/'):
            src = re.sub('^(from .*|@export_abi)$','',src,flags=re.M)
        parts.append(src)
    return '\n'.join(parts)


def tests(data):
    labels, args = zip(*(row.split('\t') for row in data.splitlines()))
    assert list(labels)==['plan','launch','missing','value','valid','value','valid','value','valid','unit']
    assert [args[i] for i in (4,6,8,9)] == ['1','0','0','0']
    match = (ROUTE/'oracle/test.lsrk').read_text()
    match = match[match.index('fn cr_matches('):match.index('fn cr_nav(')]
    text = match.replace('cr_matches', 'cp_session_cases_matches') + (HERE/'route.lsrk').read_text()
    for key, index in zip(['PLAN','LAUNCH','MISSING','ORIGINAL','DUPLICATE','UNMATCHED'], [0,1,2,3,5,7]):
        text = text.replace(key+'_DATA', literal(bytes.fromhex(args[index])))
    words, tail = divmod(len(bytes.fromhex(args[0])), 4)
    assert tail == 0 and 0 < words <= 4096
    actual = ['plan_ok', 'opened', 'roundtrip', 'repeated', 'unmatched']
    validated = dict(zip(['valid', 'repeat_valid', 'missing_valid', 'unit_valid'],
                         [args[i] == '1' for i in (4, 6, 8, 9)]))
    expected = dict.fromkeys(actual, True)
    expected.update(validated)
    fields = re.findall(r'^  (\w+): bool$', text, re.M)
    assert set(fields) == set(expected)
    initial = ', '.join(f'{field}: {str(not expected[field]).lower()}' for field in fields)
    checks = ['pub fn test_cp_session_cases_forged() -> bool:', '  facets no_gc, fuel',
              f'  var seen=CpSessionCasesRouter({initial}, heap_error: 0xffffffff)',
              '  if cp_session_cases_forged(edit seen:)!=0: return false']
    checks.extend(f'  if seen.{k}!={str(v).lower()}: return false' for k, v in expected.items())
    checks.append('  return seen.heap_error==0')
    return text.replace('PLAN_WORDS', str(words)) + chr(10).join(checks) + chr(10)


EDITS = [
    ('duplicate','if rtU(a: rtAt(a: ids, i: k, h:), h:)==id: return 0',
     'if rtU(a: rtAt(a: ids, i: k, h:), h:)==id: return r'),
    ('unmatched','if m==0 or not rtEq(a: rtName(row: e, h:), b: rtName(row: m, h:), h:): return 0',
     'if m==0 or not rtEq(a: rtName(row: e, h:), b: rtName(row: m, h:), h:): return r'),
]


def pending(run, rust, work, flags):
    """Keep the four real font cases for the missing styles and admission providers."""
    tests = rust/'engine/core-plan/tests'
    text = (tests/'routes.rs').read_text()
    name = 'route_font_size_checks_closed_alternatives_for_named_text_styles'
    case = text[text.index('fn ' + name):]
    fixture = 'fixtures/route-font.contract'
    shutil.copyfile(tests/fixture, work/'route-font.contract')
    case = case.replace(fixture, 'route-font.contract')
    mark = '        (missing, guard_calls(&plan), named)'
    assert case.count(mark) == 1
    case = case.replace(mark, r'''        let calls = guard_calls(&plan);
        println!("{source:?}\t{missing:?}\t{calls:?}\t{named}");
        (missing, calls, named)''')
    (work/'font.rs').write_text(case + f'\nfn main() {{ {name}(); }}\n')
    run(2, 'rustc', '--edition=2024', *flags, work/'font.rs', '-o', work/'font', cwd=rust)
    data = run(2, './font')
    assert len(data.splitlines()) == 4
    return data
