from pathlib import Path
import shutil, os
def install(game,work):
    src=game/'web/src'
    os.environ['WEB_ABI']=str(work/'abi/web.rs')
    for f in Path("oracle/adapter").glob('*.rs'):
        if f.name in ("names.rs","page.rs"):
            shutil.copyfile(f,src/"schema"/f.name)
            continue
        if f.name=='build.rs':
            shutil.copyfile(f,game/"web"/"web_link.rs")
            manifest=game/"web"/"Cargo.toml"
            manifest.write_text(manifest.read_text().replace("[package]", '[package]\nbuild = "web_link.rs"'))
        else:
            shutil.copyfile(f,src/f.name)
    shutil.copyfile(work/"reload_code.rs",src/"reload_code.rs")
    bridge=src/'bridge.rs'
    stock=Path(os.environ["RUST_TREE"])/'game/web/src/bridge.rs'
    rust=stock.read_text()
    with bridge.open('a') as f:
        f.write(rust[rust.index('#[cfg(all(test, debug_assertions))]\nmod packet_tests'):])
    canvas=game/'web/examples/canvas2d'
    shutil.copyfile("oracle/canvas/game.rs",canvas/"game.rs")
    shutil.copyfile(work/"constants.rs",canvas/"constants.rs")
    demo=canvas/'schema.rs'
    code=demo.read_text()
    demo.write_text(Path("oracle/canvas/demo.rs").read_text()+"\n"+code[code.index("#[test]"):])
