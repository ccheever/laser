use std::{fs, path::Path};

fn original(root:&Path,app_dir:&Path,dir:&Path)->Result<(),String> {
    // ORIGINAL LOCK BLOCK
    Ok(())
}

fn fixture(path:&Path,state:u8,byte:u8) {
    match state {
        0=>(),
        1=>fs::write(path,[byte]).unwrap(),
        2=>fs::create_dir(path).unwrap(),
        _=>unreachable!()
    }
}

fn main() {
    let base=Path::new("cases");
    fs::create_dir(base).unwrap();
    for app in 0..3 {
        for game in 0..3 {
            for destination in 0..4 {
                let root=base.join(format!("{app}-{game}-{destination}"));
                let app_dir=root.join("app");
                let dir=root.join("out");
                let target=dir.join("Cargo.lock");
                fs::create_dir_all(&app_dir).unwrap();
                fs::create_dir(root.join("game")).unwrap();
                fixture(&app_dir.join("Cargo.lock"),app,1);
                fixture(&root.join("game/Cargo.lock"),game,2);
                // The fourth variant makes the destination parent a file.
                if destination==3 {fs::write(&dir,b"occupied").unwrap();}
                else {fs::create_dir(&dir).unwrap();fixture(&target,destination,3);}
                let failure=original(&root,&app_dir,&dir).is_err();
                let observed=if target.is_dir(){4}else{fs::read(target).map(|v|v[0]).unwrap_or(0)};
                println!("{app}\t{game}\t{destination}\t{}\t{observed}",failure as u8);
            }
        }
    }
}
