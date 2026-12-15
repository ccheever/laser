// Only values the original declares const or static are materialized here.
use std::{fmt::Write, fs, path::Path};
include!("source.rs");

fn main() {
    let path = Path::new("overlay/game/3d/src");
    let mut finishes = String::from("pub const FINISHES: &[(&str,Override)]=&[\n");
    for i in 0..k::g3_finish_count().unwrap() {
        let mut buf = [0; 64];
        let n = k::g3_finish_name(i, &mut buf).unwrap() as usize;
        let name = std::str::from_utf8(&buf[..n]).unwrap();
        let value = k::g3_finish(i).unwrap();
        writeln!(
            finishes,
            "({name:?},crate::bridge::from_over(g3_native::{value:?})),"
        )
        .unwrap();
    }
    fs::write(path.join("finish_table.rs"), finishes + "];\n").unwrap();
    let mut files: Vec<_> = fs::read_dir(path)
        .unwrap()
        .map(|p| p.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "wgsl"))
        .collect();
    files.sort();
    fs::create_dir(path.join("kept")).unwrap();
    fs::write(path.join("kept/fixture.src"), SOURCE).unwrap();
    files.push(path.join("kept/fixture.src"));
    for file in files {
        let src = fs::read(&file).unwrap();
        let n = usize::try_from(k::g3_keep(&src, &mut []).unwrap()).unwrap();
        assert!(n <= src.len() + 1);
        let mut buf = vec![0; n];
        assert_eq!(k::g3_shader(&src, false, &mut buf).unwrap(), n as u64);
        let name = file.file_name().unwrap().to_str().unwrap();
        fs::write(path.join("kept").join(format!("{name}.txt")), buf).unwrap();
    }
    for i in 0..6 {
        println!("{}", k::g3_list(i).unwrap());
    }
}
