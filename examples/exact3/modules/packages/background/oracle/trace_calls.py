"""Check the actual Rust-to-K calls separately from nested K calls.

All instrumentation and negative controls live in the disposable workspace.
The unmodified integration tests run against the normal release archive first.
"""
import json
import os
import re
import shlex
import subprocess


def bindings(pkg, entries):
    # Only the generated Rust binding sees the direct calls. bg_schedule
    # calling bg_validate internally must never count as such a call.
    path = pkg / 'src/background.rs'
    seen = set()

    def enter(match):
        fn = match[1]
        seen.add(fn)
        extra = """
    eprintln!("CODEC {shape} {event}");
    if std::env::var("BG_SKIP_SHAPE").ok().as_deref()==Some(&shape.to_string()) {
        return Ok(0);
    }""" if fn=='bg_codec' else ''
        return match[0] + f'''
{extra}
    eprintln!("DIRECT {fn}");
    if std::env::var("BG_SKIP_DIRECT").as_deref() == Ok("{fn}") {{
        return Ok(0);
    }}'''

    code = re.sub(r'(?m)^pub fn (bg_\w+)\([^\n]*\) -> Result[^\n]* \{', enter, path.read_text())
    assert seen == entries, (seen, entries)
    path.write_text(code)


def direct(log):
    return re.findall(r'(?m)^DIRECT (bg_\w+)$', log)


def check_scale(tmp, tree, run, cargo, reference):
    actual = run('scale-adapter', cargo, cwd=tree)
    assert actual == reference, 'growing host diverged from Rust'
    ids = json.loads(actual)
    log = (tmp/'scale-adapter.log').read_text()
    calls = direct(log).count('bg_native')
    projections = direct(log).count('bg_history')
    assert projections == 0, 'registration reprojected the wake history'
    # One constructor, one call per registration, one active ID query.
    retries = calls - len(ids) - 2
    assert retries == 0, f'{retries} retries on growing host'
    return dict(registrations=len(ids), native_calls=calls, retries=retries, history_calls=projections)


def validate_body(code):
    start = code.index('pub fn validate_sync_registration(')
    return code[start:code.index('\n}', start)+2]


def trace(tmp, tree, src, run, cargo, vectors, rust, pkg, scale_cmd, scale_reference):
    path = tmp/'trace'
    path.mkdir(exist_ok=True)
    actual = (tmp/'abi/background.c').read_text()
    functions = set(re.findall(r'(?m)^(?:pub )?fn (bg_\w+)\(', src))
    entries = set(re.findall(r'@export_abi\npub fn (bg_\w+)\(', src))
    bindings(pkg, entries)
    scale = check_scale(tmp, tree, run, scale_cmd, scale_reference)

    def enter(match):
        fn = match[1]
        body = match[0] + '\n    fprintf(stderr, "ENTER '+fn+'\\n");'
        if fn in entries:
            body += '\n    if (getenv("BG_SKIP") && !strcmp(getenv("BG_SKIP"), "'+fn+'")) { *out_ret=0; return 0; }'
        return body

    pattern = r'(?m)^(?:static )?uint32_t laser_(bg_\w+)\([^\n]*\) \{'
    instrumented, n = re.subn(pattern, enter, actual)
    assert n == len(functions), (n, len(functions))
    (path/'trace.c').write_text('#include <stdio.h>\n#include <stdlib.h>\n#include <string.h>\n'+instrumented)
    run('trace-cc', shlex.split(os.environ.get('CC', 'cc')) +
        ['-O0', '-std=c11', '-ffp-contract=off', '-Iabi', '-c', 'trace/trace.c', '-o', 'trace/trace.o'])
    (path/'libbg.a').unlink(missing_ok=True)
    run('trace-ar', shlex.split(os.environ.get('AR', 'ar')) + ['rcs', 'trace/libbg.a', 'trace/trace.o'])
    os.utime(tmp/'libbg.a')
    os.environ['BACKGROUND_ABI'] = str(path)
    reproduced = run('trace', cargo, cwd=tree)
    (tmp/'adapter.jsonl').write_text(reproduced)
    assert reproduced == vectors, 'Adapter outputs differ from Rust, see adapter.jsonl'
    log = (tmp/'trace.log').read_text()
    hits = set(re.findall(r'(?m)^ENTER (bg_\w+)$', log))
    assert hits == functions, sorted(functions-hits)
    assert set(direct(log)) == entries, sorted(entries-set(direct(log)))

    # Demand a direct K call for each public read and write, even when
    # nested types would still reach the same entry via another shape.
    probes = re.findall(r'(?ms)^READ (\d+)\n(.*?)^WRITE \1\n(.*?)^END \1$',log)
    assert [int(p[0]) for p in probes]==[1,2,3,4,6,7,8]
    for shape,read,write in probes:
        assert f'CODEC {shape} 2\n' in read and f'CODEC {shape} 4\n' in read
        assert f'CODEC {shape} 0\n' in write and f'CODEC {shape} 1\n' in write

        if int(shape)>5:
            assert 'CODEC 5 2' in read and 'CODEC 5 2' in write
    skipped_shapes = []
    for shape in map(str,range(1,9)):
        proc = subprocess.run(['../debug/examples/bg_vectors'],cwd=tmp,text=True,
            capture_output=True,env=dict(os.environ,BG_SKIP_SHAPE=shape),timeout=60)
        assert f'CODEC {shape} ' in proc.stderr and (proc.returncode or proc.stdout != vectors)
        skipped_shapes.append(int(shape))
    refused = {}
    for flag in ('BG_SKIP', 'BG_SKIP_DIRECT'):
        refused[flag] = []
        for fn in sorted(entries):
            proc = subprocess.run(['../debug/examples/bg_vectors'], cwd=tmp, text=True,
                capture_output=True, env=dict(os.environ, **{flag: fn}), timeout=60)
            assert fn in direct(proc.stderr), fn
            if flag == 'BG_SKIP':
                assert 'ENTER '+fn+'\n' in proc.stderr, fn
            assert proc.returncode or proc.stdout != vectors, 'accepted skipped '+fn
            (path/(flag+'-'+fn+'.log')).write_text(proc.stderr+proc.stdout)
            refused[flag].append(fn)

    # Seed the auditor's exact fallback. Outputs and nested call coverage
    # must stay identical, while the missing direct binding must be visible.
    adapter = pkg/'src/lib.rs'
    original = adapter.read_text()
    fallback = validate_body((rust/'modules/packages/background/src/lib.rs').read_text())
    try:
        adapter.write_text(original.replace(validate_body(original), fallback))
        assert run('rust-fallback', cargo, cwd=tree) == vectors
        fault = (tmp/'rust-fallback.log').read_text()
        assert 'ENTER bg_validate\n' in fault
        missing = entries-set(direct(fault))
        assert missing == {'bg_validate'}, missing
    finally:
        adapter.write_text(original)
    return dict(codec_roundtrips=len(probes), skipped_shapes_refused=skipped_shapes, functions_hit=sorted(hits), direct_calls=sorted(entries),
                skipped_entries_refused=refused['BG_SKIP'],
                skipped_bindings_refused=refused['BG_SKIP_DIRECT'],
                rust_fallback_refused=sorted(missing), growing_host=scale)
