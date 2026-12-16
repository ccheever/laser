"""Perturb a real K reply, then link a separate stock-return control for each caller."""
import hashlib
import json
import os
import re
import subprocess
from pathlib import Path


def stock_answers(vectors):
    # The Rust fixture supplies records, events, refusals and booleans. Project the
    # selected observation to the binding's scalar (including operation ordinals).
    # Output loans are not perturbed. Never learn an answer from the K binding.
    rows = [json.loads(line) for line in vectors.splitlines()]
    def first(kind, accept=lambda r: True):
        return next(r for r in rows if r[0] == kind and accept(r))

    def size(text):
        return len(text.encode())

    return {'xtc_'+key: int(value) for key, value in {
        'release_decode': len(bytes.fromhex('12'*32)) == 32,
        'release_signature_hex': first('signature')[2] == '',
        'release_signed_message': size(first('message')[-1]),
        'release_is_valid_semver_label': first('label')[2],
        'http_validate_origin_url': first('origin')[3],
        'transport_url': size(first('request')[-1]),
        'transport_timeout': first('timeout')[2],
        'http_step': 1,  # 200 reads Content-Length first
        'http_reason': size(first('response')[-1]),
        'release_read_step': first('parent')[3],
        'release_read_reason': size(first('changed')[-1]),
        'release_verify_head': first('head')[3],
        'release_parse_record': first('record')[-1] is not None,
        'transport_remaining': 1,  # equal Instants give Some(ZERO)
        'transport_step': 0,  # constructing a directory/download succeeded
        'release_stage': 1,  # first staged_file effect creates the tempfile
        'release_archives_step': 7,  # borrow core pin for first fetch
        'transport_route': first('route')[5],
        'transport_policy': 1 | 2 | 4,  # debug, dev CA, located
        'transport_ca': 1,  # first enabled lookup, before any fallback
        'transport_name': size(first('request')[3]),
        'http_error': first('error')[7],
        'pem_certificates': first('pem')[3] is not None,
        'pem_error': size(first('pem', lambda row: row[3] is not None)[3]),
        'bundle_step': first('bundle')[1][0][0],
        'bundle_reason': size(first('bundle')[3]),
        'roots_step': 2,  # explicit file, request a read
        'roots_text': first('roots', lambda row: row[7] is not None)[7] is not None,
        'release_pin': size(first('pin')[-1]),
        'release_time': int(first('epoch')[-1] is not None),
        'release_observe': int(first('observe')[-1] is not None),
        'http_attempt': first('attempt')[3][0],
    }.items()}


def instrument(bindings, src):
    # The adapter is installed from these files, including its inline conversions.
    entries = set(re.findall(r'\bxtc::(xtc_\w+)\(', '\n'.join(
        (src/'oracle'/p).read_text() for p in ('driver.rs', 'http_driver.rs', 'transport_overlay.py', 'route.rs'))))
    exports = set(re.findall(r'@export_abi\s+pub fn (xtc_\w+)\(',
                  '\n'.join(p.read_text() for p in src.glob('*.lsrk'))))
    assert entries == exports, (entries - exports, exports - entries)
    seen = set()
    conditions = {
        'xtc_http_reason': 'tag == 3 && label == b"data"',
        'xtc_release_read_reason': 'tag == 4 && kind == b"head" && limit == 8',
        'xtc_roots_step': 'action == 0 && !mac && path == 2 && url.starts_with(b"https://")',
    }

    def alter(match):
        body, name, kind = match[0], match[1], match[2]
        if name not in entries:
            return body
        seen.add(name)
        wrong = '!out_ret' if kind == 'bool' else 'out_ret ^ 1'
        if name.endswith(('_step', '_attempt', '_route', '_ca', '_stage')):
            wrong = '0' if name != 'xtc_transport_step' else '255'
        assert body.count('Ok(out_ret)') == 1
        start = body.index('{') + 1
        cond = conditions.get(name, 'true')
        cast = 'v != 0' if kind == 'bool' else f'v as {kind}'
        return body[:start] + f'''
    if std::env::var("XTC_FAULT").as_deref() == Ok("skip {name}") {{
        eprintln!("skip {name}");
        return Ok(Default::default());
    }}
''' + body[start:].replace('Ok(out_ret)', f'''
    if std::env::var("XTC_FAULT").as_deref() == Ok("change {name}") && out_ret != ({wrong}) {{
        eprintln!("change {name}");
        return Ok({wrong});
    }}
    static FIRED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if std::env::var("XTC_FAULT").as_deref() == Ok("probe {name}") && ({cond})
        && out_ret != ({wrong}) && !FIRED.swap(true, std::sync::atomic::Ordering::Relaxed) {{
        eprintln!("probe {name}");
        let changed = {wrong};
        if let Some(v) = crate::substitute("{name}") {{
            eprintln!("stock {name}");
            assert_eq!(out_ret as u64, v, "wrong stock projection for {name}");
            return Ok({cast});
        }}
        return Ok(changed);
    }}
    Ok(out_ret)''')

    code = re.sub(r'(?ms)^pub fn (xtc_\w+)\([^\n]*\) -> Result<(\w+), LaserError> \{.*?^\}',
                  alter, bindings.read_text())
    assert seen == entries and entries, entries - seen
    bindings.write_text(code)
    # Compile the oracle once. Each tiny separate executable selects exactly
    # one binding whose changed result will be discarded after the call.
    main = bindings.parent/'main.rs'
    main.write_text(main.read_text().replace('fn main() {', '''
static SUBSTITUTE: std::sync::OnceLock<fn(&str) -> Option<u64>> = std::sync::OnceLock::new();
fn substitute(name: &str) -> Option<u64> { SUBSTITUTE.get().unwrap()(name) }
pub fn start(control: fn(&str) -> Option<u64>) {
    SUBSTITUTE.set(control).unwrap();'''))
    config = bindings.parent/'Cargo.toml'
    config.write_text(config.read_text().replace('[[bin]]\nname = "xtc-transport-oracle"', '[lib]\nname = "xtc_impact"'))
    return sorted(entries)


def controls(work, artifacts, names, vectors):
    answers = stock_answers(vectors)
    assert set(answers) == set(names), set(answers) ^ set(names)
    outcomes = {}
    exe = work/'control'
    libraries = [Path(path) for item in artifacts if item.get('reason')=='compiler-artifact'
                 for path in item['filenames'] if path.endswith(('.rlib','.dylib','.so','.dll'))]
    impact, = [p for p in libraries if p.name=='libxtc_impact.rlib']
    deps = ['-L'+str(p) for p in sorted({path.parent for path in libraries})]

    def link(entry):
        selected = '{ let _ = name; None }' if entry is None else f'(name == "{entry}").then_some({answers[entry]})'
        source = 'fn main() { xtc_impact::start(|name| '+selected+'); }\n'
        (work/'control.rs').write_text(source)
        subprocess.run(['rustc','--edition=2021','control.rs','--extern',
                        'xtc_impact='+str(impact),
                        *deps,'-L',work,
                        '-l','static=transport','-o',exe],cwd=work,check=True,timeout=120)
        return hashlib.sha256(source.encode()).hexdigest()

    def execute(key, stock=None):
        result = subprocess.run([exe], cwd=work, env=dict(os.environ, XTC_FAULT=key),
                                capture_output=True, timeout=120)
        errors = result.stderr.decode(errors='replace').splitlines()
        if key and key not in errors:
            raise RuntimeError(f'{key} never reached: {errors[-6:]}')
        if stock is not None and 'stock '+stock not in errors:
            raise RuntimeError('stock return not reached for '+stock)
        panic = result.returncode == 101 and any('panicked at' in line for line in errors)
        if panic or (result.returncode == 0 and result.stdout != vectors):
            return dict(exit=result.returncode, result='panic' if panic else 'changed vectors')
        if result.returncode != 0:
            raise RuntimeError(f'{key} invalid control exit {result.returncode}: {errors[-6:]}')
        return None

    link(None)
    assert execute('') is None
    for name in names:
        for variant in ('skip', 'change', 'probe'):
            key = variant + ' ' + name
            verdict = execute(key)
            if verdict is None:
                raise RuntimeError(f'{key} was ignored by the caller')
            outcomes[key] = verdict
    for name in names:
        digest = link(name)
        result = execute('probe '+name, stock=name)
        # Exactly the same probe must now lose impact. A projection error,
        # crash, uncalled entry or unrelated vector delta is not a success.
        if result is not None:
            raise RuntimeError(f'{name} substitution failed to restore Rust vectors: {result}')
        outcomes['stock '+name] = dict(answer=answers[name], build_sha256=digest,
                                       result='refused: changed K reply lost impact')
    print('transport stock-return builds refused', len(names), flush=True)
    return outcomes
