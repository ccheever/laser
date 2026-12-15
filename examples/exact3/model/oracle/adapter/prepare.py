"""Build a disposable adapter workspace. Rust test files are copied verbatim."""
import os
from pathlib import Path
import shutil
s=Path(os.environ['S'])
root=s/'integrated'
for name in ['model','explore']:
    shutil.copytree(Path(os.environ['R']).parent/name,root/name,dirs_exist_ok=True)
(root/'Cargo.toml').write_text('[workspace]\nresolver="3"\nmembers=["model","explore","model-k"]\n')
ffi=root/'model-k'
ffi.mkdir(exist_ok=True)
(ffi/'Cargo.toml').write_text('[package]\nname="model-k"\nversion="0.1.0"\nedition="2024"\n[lib]\npath="model.rs"\n')
shutil.copy(s/'abi/model.rs',ffi)
src=root/'model/src'
manifest=src.parent/'Cargo.toml'
manifest.write_text(manifest.read_text().replace('[dependencies]','[dependencies]\nmodel-k = { path = "../model-k" }'))
engine=src/'engine.rs'
orig=engine.read_text()
adapter=Path('oracle/adapter/engine.rs').read_text()
decoder=Path('oracle/subject.rs').read_text()
decoder=decoder[decoder.index('fn read<'):decoder.index('struct Subject')]
engine.write_text(orig[:orig.index('macro_rules! faulty')]+orig[orig.index('/// The complete declared'):orig.index('/// All mutable')]+
    'use model_k::model_run;\n'+decoder+adapter)
for f in src.glob('tests*.rs'):
    assert f.read_bytes()==(Path(os.environ['R'])/'src'/f.name).read_bytes()
for f in (root/'explore/src').glob('*.rs'):
    assert f.read_bytes()==(Path(os.environ['R']).parent/'explore/src'/f.name).read_bytes()
