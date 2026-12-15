import os
import re

from .overlay import install
from .decoders import compare
from . import bypass


def integrated(lane, work, run):
    # The stock oracle and the overlay have crates with identical names.
    # Keep their build artifacts separate through the last rustdoc invocation.
    os.environ['CARGO_TARGET_DIR'] = str(lane/'scratch/store-integrated-target')
    os.environ['STORE_BINDINGS'] = str(work/'abi/store.rs')
    os.environ['STORE_BUILD'] = str(work)
    os.environ['SLOT_BINDINGS'] = str(work/'cells/directory.rs')
    os.environ['SLAB_BINDINGS'] = str(work/'owner/slab.rs')
    os.environ['TIE_BINDINGS'] = str(work/'queue/ties.rs')
    os.environ['HOLD_BINDINGS'] = str(work/'loans/holds.rs')
    game = install(lane, work)
    generated = compare(lane, work, game, run)
    print('Generated', generated, flush=True)
    release = run('cargo', 'check', '--locked', '--offline', '--release',
                  '-p', 'exact-game-store', '-p', 'exact-game-core', cwd=game)
    (work/'release-check.log').write_text(release)
    expected = bypass.setup(lane, work, game, run)
    entries = bypass.instrument(work, game)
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
    probes = bypass.check(work, game, entries, output, expected, run)
    return dict(release_check='passed', generated=generated, bypass=probes, scope='Base operations, tie queue, page directories, page slots, atomic table retention, masks, header reads, page ranges, row offsets and table budgets, hold decisions and fallback diagnostics, allocator, marks, query matching, run boundaries, row hashing and paged directory paths. Other Rust bodies still linked.', tests=counts)
