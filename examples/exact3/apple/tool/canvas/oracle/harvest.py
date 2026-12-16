"""Compile the pinned functions verbatim with the recorder's release rlib."""
import json
import os
from pathlib import Path


def reference(rust, root, work, run):
    target = work.parent / 'optimized'
    env = dict(os.environ, CARGO_TARGET_DIR=str(target), CARGO_PROFILE_RELEASE_LTO='false')
    log = run(['cargo','build','--offline','--locked','--release','-p','exact-canvas',
               '--message-format=json'], cwd=rust, env=env)
    libs = [Path(f) for line in log.splitlines() if line.startswith('{')
            for f in json.loads(line).get('filenames',[]) if f.endswith('.rlib')]
    lib = next(p for p in libs if p.name.startswith('libexact_canvas'))
    src = rust/'apple/tool/src'
    build = (src/'build/canvas.rs').read_text()
    header = build[build.index('pub(super) fn header()'):build.index('#[cfg(test)]\n#[path')]
    recording = (src/'recorded_canvas.rs').read_text().split('/// The ordinary')[0]
    recording = recording.replace('../../canvas/commands.rs', str(rust/'apple/canvas/commands.rs'))
    (work/'reference.rs').write_text('mod recorded_canvas {\n'+recording+
                                     '}\nmod build {\n'+header+'}\n')
    return ['rustc','--edition=2021','-O','-Cpanic=abort','--extern',f'exact_canvas={lib}',
            *[f'-Ldependency={d}' for d in sorted({p.parent for p in libs})]]


def harvest(rust, root, work, run):
    args = reference(rust,root,work,run)
    tests = (rust/'apple/tool/tests/canvas_2d.rs').read_text()
    body = tests[tests.index('fn recorded_commands_admit'):tests.index('#[test]\nfn unsupported_canvases')]
    body = body.replace('use exact_apple_tool::recorded_canvas::commands;', '')
    body = body.replace('#[test]', '').replace('Result<String>', 'Result<String, String>')
    (work/'inputs.rs').write_text(body)
    (work/'harvest.rs').write_text((root/'oracle/harvest.rs').read_text())
    run(args+['harvest.rs','-o','harvest'])
    rows = []
    for line in run(['./harvest']).splitlines():
        name, raw, expected = line.split(':')
        rows.append((name,bytes.fromhex(raw),bytes.fromhex(expected)))
    return rows
