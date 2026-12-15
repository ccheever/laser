"""Replay committed vectors in kmutate's working copy."""
from pathlib import Path
import os
import subprocess
import tempfile


def canonical(text):
    return text.expandtabs(2).strip() + '\n'


def join():
    paths = Path('oracle/order').read_text().splitlines()
    return '\n'.join(canonical(Path(p).read_text()) for p in paths)


def tests():
    extra = Path('oracle/limits.lsrk')
    return Path('oracle/vectors.txt').read_text() + ('\n' + canonical(extra.read_text()) if extra.exists() else '')


def suites(program):
    """Partition by algorithm. Keep all transitive K declarations for each group."""
    import re
    decl = re.compile(r'(?m)^(?:@export_abi\n)?(?:pub )?(?:fn|const|record) (\w+)')
    matches = list(decl.finditer(program))
    table = {}
    groups = {}
    for i, match in enumerate(matches):
        name = match[1]
        assert name not in table
        table[name] = program[match.start():matches[i+1].start() if i+1 < len(matches) else None]
        if name.startswith('test_'):
            group = re.sub(r'[\d_].*', '', name.removeprefix('test_sc_'))
            for family in ('open seal aad bad check counter split high', 'seed edsign edverify rng', 'psign pverify scalar compact', 'display hkdferror', 'mac verify hkdf pb empty macpad window'):
                if group in family.split():
                    group = family
                    break
            groups.setdefault(group, set()).add(name)
    for selected in groups.values():
        pending = list(selected)
        while pending:
            for dep in re.findall(r'\b\w+\b', table[pending.pop()]):
                if dep in table and dep not in selected:
                    selected.add(dep)
                    pending.append(dep)
        yield '\n'.join(block for key, block in table.items() if key in selected)


def replay():
    import hashlib
    target = Path(os.environ['CARGO_TARGET_DIR']).resolve() / 'module-audit' / 'mutation-wasm'
    target.mkdir(exist_ok=True, parents=True)
    compiler = Path(os.environ['LASER']).resolve()
    version = str((compiler, compiler.stat().st_mtime_ns))
    with tempfile.TemporaryDirectory(dir=target) as tmp:
        src = Path(tmp) / 'trial.lsrk'
        output = src.with_suffix('.wasm')
        modules = []
        vectors = tests()
        for body in suites(join() + '\n' + vectors):
            # Reuse only byte-identical compiled programs. Execute every vector afresh.
            wasm = target / (hashlib.sha256((version + body).encode()).hexdigest() + '.wasm')
            if not wasm.exists():
                src.write_text(body)
                subprocess.run([compiler, 'build', src, '--dev', '--lean', '--target=wasm32',
                                '-o', output], check=True, timeout=120, cwd=tmp)
                output.replace(wasm)
            modules.append(wasm)
        result = subprocess.check_output(['node', 'oracle/wasm.js', *modules], text=True, timeout=20)
        assert int(result.split()[-1]) == vectors.count('pub fn test_')


if __name__ == '__main__':
    replay()
