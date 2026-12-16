"""Suppress each K binding in each direction exercised by the integration probe."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys

entries = """
entity_words roll_key_words_u64 name_words clock_draw
lz_candidate delivery_loan section_append cue_kind_named delivery_start_tick
message_read cue_read outbox_new outbox_snapshot outbox_message outbox_cue
outbox_confirmed outbox_take outbox_discard delivery_list outbox_equal
delivery_open outbox_open delivery_plan delivery_row
""".split()
directions = {
    'delivery_loan': [('compress', '!decode'), ('decompress', 'decode && !retry'),
                      ('retry', 'decode && retry')],
    'section_append': [('compress', '!decode'), ('decompress', 'decode')],
    'delivery_open': [('message', '!cue'), ('cue', 'cue')],
    'delivery_row': [('message', '!cue'), ('cue', 'cue')],
}


fields = '''bool u8 u16 u32 u64 i8 i16 i32 i64 f32 f64 take length count
            bytes text section finish seq str progress'''.split()
for binding in ('message_read', 'cue_read'):
    directions[binding] = [(name, f'op == {i}') for i, name in enumerate(fields)]


def faults(entry):
    for mode, condition in directions.get(entry, [('', 'true')]):
        yield 'gc_' + entry + (':' + mode if mode else ''), condition


def instrument(out):
    text = (out / 'abi/gc.rs').read_text()
    for entry in entries:
        pattern = rf'(pub fn gc_{entry}\(.*\) -> Result<.*> \{{\n)'
        # Cache only the selected fault. A process can encode before decoding.
        fault = ''
        for i, (name, guard) in enumerate(faults(entry)):
            fault += f"""
    static SKIP{i}: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if ({guard}) && *SKIP{i}.get_or_init(|| std::env::var("GC_SKIP").as_deref() == Ok("{name}")) {{
        eprintln!("bypassed {name}");
        return Err(LaserError::Fail(931));
    }}
"""
        text, n = re.subn(pattern, lambda m: m[1] + fault, text)
        assert n == 1, entry
    (out / 'probed.rs').write_text(text)


owner_methods = {'new', 'create', 'start', 'message', 'cue', 'describe', 'read', 'install', 'digest'}


def owner_faults(method):
    if method in ('read', 'install'):
        yield f'pending_{method}:message', '!arg_cue'
        yield f'pending_{method}:cue', 'arg_cue'
    else:
        yield f'pending_{method}', 'true'


def owner_probe(out, lib):
    # Only the extra example includes this instrumented binding.
    binding = (out / 'integrated').resolve().parent / 'pending/abi/pending.rs'
    code = binding.read_text()
    assert set(re.findall(r'pub fn r#(\w+)\(', code)) | {'new', 'create'} == owner_methods | {m for m, _, _ in detached_faults()}
    for method in sorted(owner_methods):
        prefix = '' if method in ('new', 'create') else 'r#'
        pos = code.index('{', code.index(f'pub fn {prefix}{method}(')) + 1
        for name, guard in owner_faults(method):
            fault = f"""
            if ({guard}) && std::env::var("GC_SKIP").as_deref() == Ok("{name}") {{
                eprintln!("bypassed {name}");
                return Err(Error::Trap);
            }}
"""
            code = code[:pos] + fault + code[pos:]
    # An omitted restart leaves the slot occupied on the next create.
    pos = code.index('{', code.index('pub fn restart(')) + 1
    code = code[:pos] + """
        if std::env::var("GC_SKIP").as_deref() == Ok("pending_restart") {
            eprintln!("bypassed pending_restart");
            return;
        }
""" + code[pos:]
    target = out.resolve() / 'probed_owner.rs'
    target.write_text(code)
    source = lib.read_text()
    assert source.count(str(binding)) == 1
    lib.write_text(source.replace(str(binding), str(target)))


registered_tags = fields[:11] + ['text', 'message', 'key', 'cue']


def detached_faults():
    yield 'mail_start', 'detached_start', 'true'
    yield 'finish', 'detached_finish', 'true'
    for mode, guard in [('full', '!arg_split'), ('cut', 'arg_split')]:
        yield 'capture', 'detached_capture_' + mode, guard
    for part, selected in [('prefix', 'arg_prefix'), ('remaining', '!arg_prefix')]:
        for stream, guard in [('message', '!arg_cue'), ('cue', 'arg_cue')]:
            yield 'mail_read', f'detached_{part}_{stream}', f'{selected} && {guard}'


def detached_probe(out):
    target = out.resolve() / 'probed_owner.rs'
    code = target.read_text()
    for method, name, guard in detached_faults():
        start = code.index('{', code.index(f'pub fn r#{method}(')) + 1
        end = code.index('        match pair as u32', start)
        if method == 'mail_read':
            guard_used = f'({guard}) && arg_info[2] > 0'
            wrong = 'arg_dst[arg_info[2] as usize - 1] ^= 1;'
        else:
            guard_used = guard
            wrong = 'return Ok(false);'
        code = code[:end] + f"""
        if {guard_used} && std::env::var("GC_SKIP").as_deref() == Ok("replace_{name}") {{
            eprintln!("replaced {name}");
            {wrong}
        }}
""" + code[end:]
        code = code[:start] + f"""
        if ({guard}) && std::env::var("GC_SKIP").as_deref() == Ok("{name}") {{
            eprintln!("bypassed {name}");
            return Err(Error::Trap);
        }}
""" + code[start:]
    target.write_text(code)


def detached_substitutions(out, binary):
    results = []
    for method, name, _ in detached_faults():
        p = subprocess.run([binary], env=dict(os.environ, GC_SKIP='replace_' + name),
                           capture_output=True, text=True, timeout=45)
        assertion = 'assertion `left == right` failed' if method == 'mail_read' else 'assertion failed:'
        if (not p.returncode or 'replaced ' + name not in p.stderr.splitlines()
                or assertion not in p.stderr):
            raise SystemExit(f'{name}: substituted transfer escaped or unrelated failure {p.stderr}')
        results.append(name)
    (out / 'detached-substitutions.json').write_text(json.dumps(results))
    print(f'{len(results)} substituted detached results rejected')


def registered_faults():
    yield 'custom', 'custom', '!src.is_empty()'
    yield 'custom_end', 'custom', 'src.is_empty()'
    for tag, name in enumerate(registered_tags):
        yield f'read_{name}', 'read', f'tag == {tag}'
        if tag >= 12:
            yield f'shape_{name}', 'shape', f'tag == {tag}'
            yield f'skip_{name}', 'skip', f'tag == {tag}'
            yield f'write_{name}', 'write', f'tag == {tag} && !dst.is_empty()'
            yield f'size_{name}', 'write', f'tag == {tag} && dst.is_empty()'


def registered_probe(out, lib):
    # Fault only this separate example. The actual game suites run against
    # the original generated binding. Check use of successful answers too.
    binding = (out / 'integrated').resolve().parent / 'registered/abi/delivery.rs'
    code = binding.read_text()
    for name, method, guard in registered_faults():
        start = code.index('{', code.index(f'pub fn gc_registered_{method}(')) + 1
        end = code.index('    Ok(out_ret)', start)
        wrong = 'return Ok(out_ret + 1);'
        if method == 'shape':
            wrong = 'dst[1] ^= 1;'
        if method == 'skip':
            wrong = 'let mut row = out_ret; row.pos ^= 1; return Ok(row);'
        if method == 'custom':
            field = 'at' if name == 'custom_end' else 'integer'
            wrong = f'let mut row = out_ret; row.{field} ^= 1; return Ok(row);'
        if method == 'read':
            field = 'text' if name == 'read_text' else 'bits'
            wrong = f'let mut row = out_ret; row.{field} ^= 1; return Ok(row);'
        code = code[:end] + f'''
    if {guard} && std::env::var("GC_SKIP").as_deref() == Ok("replace_{name}") {{
        eprintln!("replaced {name}");
        {wrong}
    }}
''' + code[end:]
        code = code[:start] + f'''
    if {guard} && std::env::var("GC_SKIP").as_deref() == Ok("registered_{name}") {{
        eprintln!("bypassed registered_{name}");
        return Err(LaserError::Fail(931));
    }}
''' + code[start:]
    target = out.resolve() / 'probed_registered.rs'
    target.write_text(code)
    source = lib.read_text()
    assert source.count(str(binding)) == 1
    lib.write_text(source.replace(str(binding), str(target)))


def substitutions(out, binary):
    results = []
    for name, _, _ in registered_faults():
        p = subprocess.run([binary], env=dict(os.environ, GC_SKIP='replace_' + name),
                           capture_output=True, text=True, timeout=45)
        if (not p.returncode or 'replaced ' + name not in p.stderr.splitlines()
                or 'assertion `left == right` failed' not in p.stderr):
            raise SystemExit(f'{name}: substituted answer escaped or unrelated failure {p.stderr}')
        results.append(name)
    (out / 'substitutions.json').write_text(json.dumps(results))
    print(f'{len(results)} substituted Data results rejected')


def rejected(binary, name, *args):
    p = subprocess.run([binary, *args], env=dict(os.environ, GC_SKIP=name),
                       capture_output=True, text=True, timeout=45)
    if p.returncode == 0:
        return False
    expected = 'Trap' if name.startswith(('pending_', 'detached_')) else 'Fail(931)'
    if name == 'pending_restart':
        expected = 'Occupied'
    if 'bypassed ' + name not in p.stderr.splitlines() or expected not in p.stderr:
        raise SystemExit(f'{name}: unrelated probe failure {p.returncode} {p.stderr}')
    return True


def run(out, binary):
    names = [name for entry in entries for name, _ in faults(entry)]
    names.extend(name for m in sorted(owner_methods) for name, _ in owner_faults(m))
    names.append('pending_restart')
    names.extend('registered_' + name for name, _, _ in registered_faults())
    names.extend(name for _, name, _ in detached_faults())
    substitutions(out, binary)
    detached_substitutions(out, binary)
    for name in names:
        if not rejected(binary, name):
            raise SystemExit(f'{name} bypass did not fail the probe')
    (out / 'skip.json').write_text(json.dumps(names))
    print(f'{len(names)} skipped K calls rejected')


if __name__ == '__main__':
    folder = Path(sys.argv[1])
    if len(sys.argv) == 2:
        instrument(folder)
    else:
        run(folder, sys.argv[2])
