"""Prove that skipping or changing a native K result reaches the oracle."""
import os
import re
import subprocess


def instrument(bindings, src):
    names = set(re.findall(r'@export_abi\s+pub fn (xtc_\w+)\(',
                '\n'.join(p.read_text() for p in src.glob('*.lsrk'))))
    seen = set()

    def alter(match):
        body, name, kind = match[0], match[1], match[2]
        if name not in names:
            return body
        seen.add(name)
        wrong = '!out_ret' if kind == 'bool' else 'out_ret ^ 1'
        if name.endswith(('_step', '_attempt', '_route', '_ca', '_stage')):
            wrong = '0' if name!='xtc_transport_step' else '255'
        assert body.count('Ok(out_ret)') == 1
        start = body.index('{') + 1
        # Test only one symbol in a process. Emit a marker inside the
        # selected branch so unrelated process failures cannot count.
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
    Ok(out_ret)''')

    code = re.sub(r'(?ms)^pub fn (xtc_\w+)\([^\n]*\) -> Result<(\w+), LaserError> \{.*?^\}',
                  alter, bindings.read_text())
    assert seen == names and names, names - seen
    bindings.write_text(code)
    return sorted(names)


def controls(exe, work, names, vectors):
    outcomes = {}
    for name in names:
        for variant in ('skip', 'change'):
            key = variant + ' ' + name
            print(key,flush=True)
            result = subprocess.run([exe], cwd=work, env=dict(os.environ, XTC_FAULT=key),
                                    capture_output=True, timeout=120)
            errors = result.stderr.decode(errors='replace').splitlines()
            panic = any('panicked at' in line for line in errors)
            if key not in errors or not (result.returncode == 101 and panic or
                                         result.returncode == 0 and result.stdout != vectors):
                raise RuntimeError(f'{key} escaped or invalid control, exit {result.returncode}\n'
                                   + '\n'.join(errors[-6:]))
            outcomes[key] = dict(exit=result.returncode,
                                 result='panic' if panic else 'changed vectors')
    print('transport omitted and changed answers detected', len(outcomes), flush=True)
    return outcomes
