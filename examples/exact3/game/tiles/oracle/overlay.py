from pathlib import Path
import shutil, os
s=Path(os.environ['S']).resolve()
root=Path(os.environ['RUST_TREE']).resolve()
dest=s/'reference'
game=dest/'game'
dest.mkdir(exist_ok=True)
for path in root.iterdir():
    if path.name not in ['game','.git','target'] and not (dest/path.name).is_symlink():
        (dest/path.name).symlink_to(path)
if game.exists(): shutil.rmtree(game)
shutil.copytree(root/'game',game,dirs_exist_ok=True,symlinks=True,ignore=shutil.ignore_patterns('target'))
adapter=Path(__file__).parent/'adapter'
for p in adapter.glob('*.rs'):
    if p.name in ('page_views.rs','page_keys.rs'):
        module='store' if p.name=='page_views.rs' else 'core'
        with (game/module/'src/paged.rs').open('a') as f: f.write('\n'+p.read_text())
    elif p.name=='projection.rs':
        with (game/'collide/src/pair.rs').open('a') as f: f.write('\n'+p.read_text())
    elif p.name=="identity.rs":
        with (game/"render-core/src/producer.rs").open("a") as f: f.write("\n"+p.read_text())
    elif p.name=='build.rs': shutil.copyfile(p,game/'tiles/build.rs')
    else: shutil.copyfile(p,game/'tiles/src'/p.name)
for path in ('lib','query','picture','kept'):
    assert (game/f'tiles/src/{path}.rs').read_bytes()==(adapter/f'{path}.rs').read_bytes()
for test in (root/'game/tiles/tests').rglob('*'):
    if test.is_file():
        assert test.read_bytes()==(game/test.relative_to(root/'game')).read_bytes()
shutil.copyfile(adapter.parent/'arrival.rs',game/'tiles/examples/arrival.rs')
shutil.copyfile(adapter.parent/'format.rs',game/'tiles/examples/formatted.rs')
