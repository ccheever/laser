"""Refresh only the disposable vocabulary join from the integrated providers."""
import os
from pathlib import Path
import shutil
import sys
import tempfile

cli=Path(__file__).resolve().parents[2]
root=cli/'vocabulary'
sys.path.insert(0,str(root/'oracle'))
sys.dont_write_bytecode=True
from prepare import prepare

work=Path(os.environ['CARGO_TARGET_DIR'])/'vocabulary'
base=max((cli.parents[1]/'base/snapshot').glob('[0-9]*'))
with tempfile.TemporaryDirectory(dir=work) as temp:
    tree=Path(temp)
    stage=tree/'cli/vocabulary'
    stage.mkdir(parents=True)
    for family in ('syntax','lower'):
        (tree/family).symlink_to(cli.parent/family,target_is_directory=True)
    for path in root.glob('*.lsrk'):
        shutil.copyfile(path,stage/path.name)
    for path in sorted((root/'vendor').rglob('*.lsrk')):
        rel=path.relative_to(root/'vendor')
        provider=base/path.name if rel.parts[0]=='base' else cli.parent/rel
        dst=stage/'vendor'/rel
        dst.parent.mkdir(parents=True,exist_ok=True)
        shutil.copyfile(provider,dst)
        assert dst.read_bytes()==provider.read_bytes()
        if dst.read_bytes()!=path.read_bytes():
            print('Refreshed',rel,'for the command join')
    prepare(stage,work)
