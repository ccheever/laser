import os
import re

from .overlay import install


def integrated(lane, work, run):
    os.environ['STORE_BUILD'] = str(work)
    os.environ['SLAB_BINDINGS'] = str(work/'owner/slab.rs')
    os.environ['TIE_BINDINGS'] = str(work/'queue/ties.rs')
    os.environ['HOLD_BINDINGS'] = str(work/'loans/holds.rs')
    game = install(lane, work)
    output = run('cargo', 'test', '--locked', '--offline', '-p', 'exact-game-store',
                 '-p', 'exact-game-core', cwd=game)
    (work/'integrated.log').write_text(output)
    # Cargo runs the binaries for each package, then their documentation.
    counts = {p: dict(passed=0, ignored=0, failed=0) for p in ['store', 'core']}
    active = None
    for line in output.splitlines():
        if line.strip().startswith(('Running ', 'Doc-tests ')):
            package = re.search('exact[-_]game[-_](store|core)', line)
            if package:
                active = package[1]
        verdict = re.match(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;', line)
        if verdict:
            for key, n in zip(['passed', 'failed', 'ignored'], verdict.groups()):
                counts[active][key] += int(n)
    for p in counts.values():
        assert p['passed'] and not p['failed']
    return dict(scope='Base operations, tie queue, page slots, masks and table budgets, hold decisions and fallback diagnostics, allocator, marks, query matching, run boundaries, row hashing and paged directory paths. Other Rust bodies still linked.', tests=counts)
