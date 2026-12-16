"""Regenerate the Apple reference with Rust's load, access and Swift writers."""
from pathlib import Path
import os,shutil,subprocess,tempfile


def reference(scratch):
    rust=Path(os.environ.get('RUST_TREE') or os.environ['EXACT3_BASE']).resolve()
    with tempfile.TemporaryDirectory(dir=scratch) as tmp:
        tree=Path(tmp)/'tree'
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
        examples=tree/'modules/schema/examples'
        examples.mkdir(exist_ok=True)
        shutil.copyfile('oracle/adapter/rows.rs',examples/'rows.inc')
        shutil.copyfile('oracle/provider_fixture.rs',examples/'provider_fixture.rs')
        source=(tree/'apple/tool/src/build/native_views.rs').read_text()
        start=source.index('pub const NATIVE_VIEW_HOOKS')
        (examples/'hooks.inc').write_text(source[start:source.index('\n\n',start)])
        env=dict(os.environ,TMPDIR=tmp)
        return subprocess.check_output(['cargo','run','-q','--offline','--locked',
            '-p','exact-module-schema','--example','provider_fixture'],cwd=tree,env=env)


if __name__=='__main__':
    scratch=Path(os.environ['SCHEMA_SCRATCH'])
    (scratch/'provider-fixtures.jsonl').write_bytes(reference(scratch))
