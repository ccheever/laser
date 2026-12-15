from pathlib import Path
import shutil, os
def install(game,work):
    src=game/'web/src'
    os.environ['WEB_ABI']=str(work/'abi/web.rs')
    for f in Path("oracle/adapter").glob('*.rs'):
        if f.name=='build.rs':
            shutil.copyfile(f,game/'web'/f.name)
        else:
            shutil.copyfile(f,src/f.name)
    bridge=src/'bridge.rs'
    stock=Path(os.environ["RUST_TREE"])/'game/web/src/bridge.rs'
    rust=stock.read_text()
    with bridge.open('a') as f:
        f.write(rust[rust.index('#[cfg(all(test, debug_assertions))]\nmod packet_tests'):])
