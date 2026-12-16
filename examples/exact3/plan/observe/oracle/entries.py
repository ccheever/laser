"""Per-entry R9 controls, generated from the adapter's own entry list.

A bypass entry calls K and then returns the Rust answer. Equality with
Rust cannot see it, and neither can a counter of completed K calls. This
control asks the converse: while one public adapter entry is on the
stack, every K result (return value and each `edit` buffer) has its low
bit flipped. An entry whose answer comes from K must then fail the
generated comparison. An entry that still passes after K was called and
corrupted under it is reported as a bypass and fails the check.

The probe is the same generated.rs, pairs.rs and adapter as grammar.py,
built once with the guards. ENTRY_CONTROL selects one entry per run.
"""
import json, os, re, shutil, subprocess, time
from pathlib import Path

CONTROL = r'''
mod entry_control {
    use std::cell::Cell;
    use std::sync::OnceLock;
    thread_local! {
        static DEPTH: Cell<usize> = const { Cell::new(0) };
        static REACHED: Cell<bool> = const { Cell::new(false) };
        static CALLED: Cell<bool> = const { Cell::new(false) };
    }
    fn target() -> &'static str {
        static T: OnceLock<String> = OnceLock::new();
        T.get_or_init(|| std::env::var("ENTRY_CONTROL").unwrap_or_default())
    }
    pub struct Guard(bool);
    impl Drop for Guard {
        fn drop(&mut self) {
            if self.0 {
                DEPTH.set(DEPTH.get() - 1);
            }
        }
    }
    pub fn enter(id: &'static str) -> Guard {
        let on = id == target();
        if on {
            if !REACHED.get() {
                REACHED.set(true);
                eprintln!("ENTRY-CONTROL reached {id}");
            }
            DEPTH.set(DEPTH.get() + 1);
        }
        Guard(on)
    }
    pub fn tainting() -> bool {
        let on = DEPTH.get() > 0;
        if on && !CALLED.get() {
            CALLED.set(true);
            eprintln!("ENTRY-CONTROL corrupted a K result");
        }
        on
    }
    pub trait Taint {
        fn taint(&mut self);
    }
    macro_rules! ints {
        ($($t:ty),*) => {$(impl Taint for $t { fn taint(&mut self) { *self ^= 1; } })*};
    }
    ints!(u8, u16, u32, u64, i8, i16, i32, i64, usize, isize);
    impl Taint for bool {
        fn taint(&mut self) {
            *self = !*self;
        }
    }
    impl Taint for f32 {
        fn taint(&mut self) {
            *self = f32::from_bits(self.to_bits() ^ 1);
        }
    }
    impl Taint for f64 {
        fn taint(&mut self) {
            *self = f64::from_bits(self.to_bits() ^ 1);
        }
    }
    impl<T: Taint> Taint for [T] {
        fn taint(&mut self) {
            for x in self {
                x.taint();
            }
        }
    }
}
#[allow(unused_imports)]
use entry_control::{enter as entry_guard, tainting, Taint};
'''

SIG = re.compile(r'^([ \t]*)pub(?:\(crate\))? (?:const |unsafe )?fn (\w+)', re.M)
IMPL = re.compile(r'^impl\b[^\n]*', re.M)


def impl_owner(line):
    """The implemented type of an impl header, without generic arguments."""
    flat, depth = '', 0
    for ch in line[4:]:
        depth += (ch == '<') - (ch == '>')
        if depth == 0 and ch not in '<>':
            flat += ch
    flat = flat.split(' where ')[0].split('{')[0]
    if ' for ' in flat:
        flat = flat.split(' for ', 1)[1]
    names = re.findall(r'[A-Za-z_]\w*', flat)
    return names[-1] if names else ''


def instrument_adapter(text, fname):
    """Insert a guard as the first statement of every public fn body."""
    out, pos, ids = [], 0, []
    for m in SIG.finditer(text):
        indent, name = m.group(1), m.group(2)
        owner = ''
        if indent:
            impls = [i for i in IMPL.finditer(text, 0, m.start())]
            if impls:
                owner = impl_owner(impls[-1].group(0)) + '::'
        # The body opens at the first brace ending a line after the name.
        brace = re.compile(r'\{[ \t]*\n').search(text, m.end())
        assert brace, (fname, name)
        line = text.count('\n', 0, m.start()) + 1
        ident = f'{fname}:{line}:{owner}{name}'
        ids.append(ident)
        out.append(text[pos:brace.end()])
        out.append(f'{indent}    let _entry_guard = crate::entry_guard({json.dumps(ident)});\n')
        pos = brace.end()
    out.append(text[pos:])
    return ''.join(out), ids


def instrument_bindings(text):
    """Corrupt every K result after its status check while tainting."""
    marker = 'LaserError::from_status(st)?;'
    parts = re.split(r'(?=^#\[inline\]\npub fn )', text, flags=re.M)
    wrapped = 0
    for i, part in enumerate(parts):
        if marker not in part:
            continue
        sig = part[:part.index('{')]
        slices = re.findall(r'(\w+): &mut \[\w+\]', sig)
        # The wrapper's status binding can shadow a parameter named st.
        # Keep each buffer as a raw pointer taken on entry.
        keep = ''.join(f' let __taint_{s}: *mut [_] = &mut *{s} as *mut [_];' for s in slices)
        part = part[:part.index('{') + 1] + keep + part[part.index('{') + 1:]
        taints = [f'crate::Taint::taint(unsafe {{ &mut *__taint_{s} }});' for s in slices]
        if 'let mut out_ret' in part:
            taints.append('crate::Taint::taint(&mut out_ret);')
        add = ' crate::hit(); if crate::tainting() { ' + ' '.join(taints) + ' }'
        assert part.count(marker) == 1
        parts[i] = part.replace(marker, marker + add)
        wrapped += 1
    assert wrapped == text.count(marker)
    return ''.join(parts), wrapped


def normal(line, root):
    """Drop the thread id and the scratch prefix so the table is stable."""
    return re.sub(r" \(\d+\)", "", line).replace(str(root) + '/', '')


def controls(d, rust, deps, run, timeout=900):
    root = d / 'entries'
    if root.exists():
        shutil.rmtree(root)
    adapter = root / 'adapter'
    adapter.mkdir(parents=True)
    ids = []
    for src in sorted(Path('oracle/adapter').glob('*.rs')):
        text, found = instrument_adapter(src.read_text(), src.name)
        (adapter / src.name).write_text(text)
        ids += found
    assert ids and len(ids) == len(set(ids))
    for name in ['fixture.rs', 'generated.rs']:
        src = Path('oracle') / name
        if src.exists():
            shutil.copyfile(src, root / name)
    (root / 'pairs.rs').write_text(Path('oracle/pairs.rs').read_text() + CONTROL)
    bindings, wrapped = instrument_bindings((d / 'port.rs').read_text())
    (adapter / 'bindings.rs').write_text(bindings)
    if (root / 'fixture.rs').exists():
        literals = sorted(set(re.findall(r'b"([^"\\]*)"', (d / 'port.lsrk').read_text())))
        (adapter / 'fixes.rs').write_text('pub const LITERALS: &[&str]=&' + json.dumps(literals, ensure_ascii=False) + ';')
    probe = root / 'probe'
    run('rustc', '--edition=2021', '-O', root / 'generated.rs', *deps, '-Lnative=' + str(d), '-lstatic=port', '-o', probe, cwd=rust)
    rows = []
    for ident in ids:
        env = dict(os.environ, ENTRY_CONTROL=ident)
        start = time.time()
        try:
            p = subprocess.run([probe], cwd=rust, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, timeout=timeout)
            code, err = p.returncode, p.stderr.decode('utf-8', 'replace')
        except subprocess.TimeoutExpired as e:
            code, err = 'timeout', (e.stderr or b'').decode('utf-8', 'replace')
        reached = 'ENTRY-CONTROL reached' in err
        called = 'ENTRY-CONTROL corrupted a K result' in err
        if not reached:
            outcome = 'not reached'
        elif not called:
            outcome = 'accessor, no K call under the entry'
        elif code == 0:
            outcome = 'BYPASS: passed with every K result corrupted'
        else:
            outcome = 'refused'
        failure = [normal(l, root) for l in err.splitlines() if 'panicked at' in l or l.startswith(('thread', 'assertion'))][:1]
        rows.append(dict(entry=ident, outcome=outcome, exit=code, seconds=round(time.time() - start, 1), first_failure=failure[0] if failure else ''))
        print(f'{outcome:40} {ident}', flush=True)
    (d / 'entries.tsv').write_text('entry\toutcome\texit\tseconds\tfirst_failure\n' + ''.join(
        f"{r['entry']}\t{r['outcome']}\t{r['exit']}\t{r['seconds']}\t{r['first_failure']}\n" for r in rows))
    shutil.copyfile(d / 'entries.tsv', 'oracle/entries.tsv')
    summary = {k: sum(r['outcome'] == k for r in rows) for k in sorted({r['outcome'] for r in rows})}
    result = dict(entries=len(ids), wrapped_k_functions=wrapped, outcomes=summary, rows=rows)
    bypass = [r['entry'] for r in rows if r['outcome'].startswith('BYPASS')]
    assert not bypass, f'adapter entries pass with corrupted K results: {bypass}'
    return result
