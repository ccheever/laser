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
    bridge=src/'bridge.rs'
    stock=Path(os.environ["RUST_TREE"])/'game/web/src/bridge.rs'
    rust=stock.read_text()
    with bridge.open('a') as f:
        f.write(rust[rust.index('#[cfg(all(test, debug_assertions))]\nmod packet_tests'):])
    canvas=game/'web/examples/canvas2d'
    walk=canvas/'game.rs'
    code=walk.read_text().replace('.hz(60)', '.hz(exact_game_web::k::gw_canvas(1).unwrap() as u32)')
    code=code.replace('logic: 0x43414e5641533244','logic: exact_game_web::k::gw_canvas(2).unwrap()')
    walk.write_text(code[:code.index('        let step')] + """
        if player.pressed("left")==player.pressed("right"){return;}
        let mut sprite=world.resource_mut::<Sprite>();
        let bits=u32::from_le_bytes([sprite.x,sprite.cell,sprite.score,0]);
        let next=exact_game_web::k::gw_walk(bits,player.pressed("left"),player.pressed("right")).unwrap();
        if next!=bits {
            [sprite.x,sprite.cell,sprite.score,_]=next.to_le_bytes();
        }
    }

""" +code[code.index('    fn present'):])
    demo=canvas/'schema.rs'
    code=demo.read_text()
    demo.write_text(code[:code.index('        println!')] + """
        let bits=u32::from_le_bytes([sprite.x,sprite.cell,sprite.score,0]);
        let mut dst=[0;128];
        let n=exact_game_web::k::gw_replay(&mut dst,bits,hash).unwrap();
        println!("{}",std::str::from_utf8(&dst[..n as usize]).unwrap());
""" +code[code.index('    } else {'):])
