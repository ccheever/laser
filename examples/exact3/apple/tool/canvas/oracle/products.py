import json
import os
import re
from pathlib import Path
from workspace import workspace


def products(rust, root, work, run):
    tree = workspace(work,rust)
    tool = rust/'apple/tool'
    fixture = tool/'tests/canvas'
    tests = (tool/'src/build/canvas_tests.rs').read_text()
    src = re.findall(r'r#"(component [\s\S]*?)"#', tests)
    src += [json.loads(x) for x in re.findall(r'("component App(?:\\.|[^"\\])*")', tests) if "\n" not in x]
    src += [(fixture/file).read_text() for file in ('retired-wake.contract','resident/app.contract',
                                                    'call-answer.contract','undrawn.contract')]
    for name in ('canvas_2d.rs','canvas_registry.rs','canvas/resident.rs'):
        text = (tool/'tests'/name).read_text()
        src += [s for _,s in re.findall(r'r(#+)"(component [\s\S]*?)"\1', text)
                if '{{' not in s and 'component Work' not in s and 'component App\n  state saved' not in s]
    src += ['component App\n  view\n    text "No surfaces"\n']
    (work/'sources.json').write_text(json.dumps(src))
    for file in ('build.rs','src/canvas_abi.rs'):
        old=tree/'apple/tool'/file
        if old.exists() and not (tool/file).exists():
            old.unlink()
    path = Path('apple/tool/src/build/canvas.rs')
    for f in ['apple/tool/src/lib.rs','apple/tool/src/recorded_canvas.rs']:
        (tree/f).write_bytes((rust/f).read_bytes())
    (tree/path).write_bytes((rust/path).read_bytes())
    return probe(tree,root,work,run,'reference')


def probe(tree,root,work,run,arm):
    path=tree/'apple/tool/src/build/canvas.rs'
    original=path.read_bytes()
    extra=b''.join((root/'oracle'/name).read_bytes()
                   for name in ['product.rs','linked_recordings.rs','staging.rs'])
    stage=work/'host-stage'
    output=work/(arm+'-staging.json')
    rows=work/(arm+'-rows.json')
    for f in (output,rows):
        f.unlink(missing_ok=True)
    env=dict(os.environ, CARGO_TARGET_DIR=str(work/'linked'), CANVAS_ARCHIVE=str(work),
             CANVAS_VECTORS=str(root/'oracle/vectors.json'), CANVAS_ROWS=str(rows),
             CANVAS_SOURCES=str(work/'sources.json'), CANVAS_STAGE=str(stage),
             CANVAS_STAGE_RESULT=str(output), EXACT_HOURLY_PRIVATE_TARGET=str(stage/'blocked'))
    try:
        path.write_bytes(original+extra)
        log=run(['cargo','test','--offline','--locked','-p','exact-apple-tool','--lib',
                 'build::canvas::','--','--skip','build::canvas::tests::'], cwd=tree, env=env)
        assert '3 passed' in log
        assert len(json.loads(output.read_text()))==15
        return json.loads(rows.read_text())
    finally:
        path.write_bytes(original)


if __name__=='__main__':
    from check import run, rust, root, work
    products(rust,root,work,run)
