"""Reproduce the tracks and sizing handoff, including state after unwinding."""
import json
import os
import runpy
import shutil
from pathlib import Path

import groups
from seams import digest, once


def owners(run, laser, work, evidence):
    abi = work / 'abi'
    abi.mkdir()
    evidence['published'] = groups.provider_libraries(run, laser, work, abi)
    with (abi / 'tracks.rs').open('a') as module:
        module.write('\npub mod session;\n')
    for folder, name in [(abi, 'tracks'), (abi, 'sizing')]:
        extra = ['-lstatic=session'] if name == 'tracks' else []
        run('rustc', '--edition=2021', '--crate-type=rlib', '--crate-name', 'gd_' + name,
            folder / f'{name}.rs', f'-Lnative={folder}', '-lstatic=' + name, *extra,
            '-o', folder / f'libgd_{name}.rlib')
    return abi


def inputs():
    sizing = Path('sizing/oracle')
    lend = runpy.run_path(str(sizing / 'lend.py'))['adapter']
    stock = lend((sizing / 'adapter/sizing.rs').read_text())
    tracks = Path('tracks/oracle/adapter/tracks.rs').read_text().split('pub(crate) fn add_fr_weight')[0]
    sweep = (sizing / 'sweep.rs').read_text() + '\n' + Path('oracle/arithmetic.rs').read_text()
    return dict(sweep=sweep, sizing=stock, tracks=tracks)


def drivers(src, evidence):
    files = inputs()
    evidence['drivers_sha256'] = {name: digest(text) for name, text in files.items()}
    stock, tracks = files['sizing'], files['tracks']
    shutil.copyfile('sizing/oracle/lend.rs', src / 'lend.rs')
    (src / 'sweep.rs').write_text(files['sweep'])
    (src / 'driver.rs').write_text((src / 'lib.rs').read_text() +
        '\nmod candidate; mod adapter_track; mod lend; mod sweep; fn main() { sweep::probe_modes(); }\n')

    # The installed sizing adapter now probes for Rust overflow directly.
    # Hold it fixed and isolate the remaining switch in the tracks adapter.
    assert 's.wrapping(0)' in stock and 'overflow(result[5]);' in stock
    return (stock, tracks), (stock, once(tracks, 'cfg!(debug_assertions)', 'cfg!(grid_overflow_checks)'))


def layout_flags(run, rust, work, debug):
    # The release workspace normally aborts on panic. We need to catch it.
    extra = [] if debug else ['--release', '--config', 'profile.release.panic="unwind"']
    raw = run('cargo', 'build', '--offline', '--locked', '--target-dir', work / 'cargo',
              *extra, '-p', 'exact-layout-grid', '--message-format=json', cwd=rust,
              env=dict(os.environ, CARGO_PROFILE_RELEASE_LTO='false'))
    libs = [Path(f) for line in raw.splitlines() if line.startswith('{')
            for f in json.loads(line).get('filenames', []) if f.endswith('.rlib')]
    layout, = [lib for lib in libs if lib.name.startswith('libexact_layout-')]
    return [f'-Ldependency={d}' for d in sorted({lib.parent for lib in libs})] + [
        f'--extern=exact_layout={layout}']


def results(output, checked):
    data = {}
    for line in output.splitlines():
        key, value = line.split(' ', 1)
        data[key] = int(value) if value.isdigit() else value
    data['matches'] = matches(data, checked)
    return data


def matches(data, checked):
    assert data['cases'] == 4096 and data['rust_panics'] == (2295 if checked else 0)
    replies = data['reply_mismatches']
    states = data['state_mismatches_on_equal_reply']
    assert 0 <= data['k_panics'] <= data['cases']
    assert abs(data['rust_panics'] - data['k_panics']) <= replies <= data['cases']
    assert 0 <= states <= data['cases'] - replies
    assert ('first_reply' in data) == (replies != 0)
    assert ('first_state' in data) == (states != 0)
    direct = True
    for key, wrapping in [('share', 'Some(-2)'), ('edge', 'Some(None)')]:
        actual, other = data[key].split()
        assert actual == ('None' if checked else wrapping)
        direct &= actual == other
    return direct and replies == states == 0


def compare(run, laser, rust, work, evidence):
    abi = owners(run, laser, work, evidence)
    src = shutil.copytree(rust / 'layout/grid/src', work / 'src')
    stock, edited = drivers(src, evidence)
    rows = evidence['arithmetic'] = []
    evidence['rustc'] = run('rustc', '--version', cwd=rust).strip()
    evidence['compiler'] = os.environ.get('GRID_COMPILER_COMMIT') or evidence['compiler']
    evidence['CARGO_PROFILE_RELEASE_LTO'] = False
    for debug in (False, True):
        flags = layout_flags(run, rust, work, debug)
        for checked in (False, True):
            cfg = ['--cfg', 'grid_overflow_checks'] if checked else []
            for variant, driver in [('published', stock), ('tracks_explicit', edited)]:
                (src / 'candidate.rs').write_text(driver[0])
                (src / 'adapter_track.rs').write_text(driver[1])
                binary = work / f'probe-{int(debug)}-{int(checked)}-{variant}'
                run('rustc', '--edition=2021', '-O', f'-Cdebug-assertions={str(debug).lower()}',
                    f'-Coverflow-checks={str(checked).lower()}', *cfg, src / 'driver.rs', *flags,
                    f'--extern=gd_tracks={abi}/libgd_tracks.rlib',
                    f'--extern=gd_sizing={abi}/libgd_sizing.rlib', '-o', binary, cwd=rust)
                row = dict(debug_assertions=debug, overflow_checks=checked, variant=variant,
                           **results(run(binary), checked))
                print(row, flush=True)
                rows.append(row)
    Path('oracle/arithmetic.json').write_text(json.dumps(evidence, indent=2) + '\n')
    for variant in ('tracks_explicit', 'published'):
        failures = sum(not r['matches'] for r in rows if r['variant'] == variant)
        if failures:
            raise SystemExit(f'{variant} diverged in {failures}/4 modes. See oracle/arithmetic.json.')
