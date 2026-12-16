"""Compare direct listed_slot calls with checked and wrapping u32 arithmetic."""
from pathlib import Path


def compare_modes(lane, game, work, run):
    def lookup(source):
        start = source.index('pub fn listed_slot(')
        return source[start:source.index('\n}', start)+2]

    original = (lane/'rust/game/store/src/component.rs').read_text()
    adapter = (game/'store/src/component.rs').read_text()
    end = original.index('pub struct ListId(pub u64);') + len('pub struct ListId(pub u64);')
    declaration = original[original.rindex('#[derive(', 0, end):end]
    source = work/'direct_lookup.rs'
    source.write_text(declaration + '\nmod stock { use super::ListId;\n' + lookup(original)
                      + '\n}\nmod adapted { use super::ListId;\n' + lookup(adapter)
                      + '\n}\n' + Path('oracle/adapter/lookup.rs').read_text())
    # Ask the generated build script for its decision. Choose the opposite
    # debug setting so using debug_assertions for overflow fails both cases.
    flags = work/'lookup_flags'
    run('rustc', '--edition=2021', game/'store/build.rs', '-o', flags)
    counts = {}
    for checked, debug in [('yes', 'no'), ('no', 'yes')]:
        options = ['-C', 'overflow-checks='+checked, '-C', 'debug-assertions='+debug]
        settings = run('env', 'PROFILE=release', 'CARGO_ENCODED_RUSTFLAGS='+'\x1f'.join(options), flags)
        wrapping = 'cargo:rustc-cfg=store_wrapping' in settings.splitlines()
        assert wrapping == (checked == 'no')
        exe = work/('lookup-'+checked)
        cfg = ['--cfg', 'store_wrapping'] if wrapping else []
        run('rustc', '--edition=2021', source, *options, *cfg, '-L', work, '-lstatic=gs', '-o', exe)
        count = int(run(exe))
        assert count == 35
        counts['wrapping' if wrapping else 'checked'] = count
    return counts
