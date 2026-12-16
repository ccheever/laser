use std::path::{Path,PathBuf};
type Result<T,E=String> = std::result::Result<T,E>;
include!("abi/canvas.rs");
include!("original_archive.rs");
mod adapted {
    use super::*;
    include!("writer.rs");
    include!("archive.rs");
}

fn main() {
    let mut seed = 412931u64;
    let mut count=0;
    let mut next=|| {
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(7);
        (seed>>32) as usize
    };
    let manifest=Path::new("link/Cargo.toml");
    let paths=[r#""a.a""#,r#""a.a/./""#,r#""dir/.a""#,r#""dir/..a""#,r#""p\u002ea""#,
               r#""a.a/..""#, r#""./ü.a""#,r#""a.a\u0000""#, r#""a.so""#, r#""a.a/.""#,
               r#"["x.a"]"#, "null","7", r#""x.a","y.a""#, r#""q.a/dir/""#];
    let targets = [r#"{"crate_types":["staticlib"]}"#, r#"{"crate_types":["rlib","staticlib"]}"#,
                   r#"{"crate_types":[["staticlib"]]}"#,r#"{"crate_types":["staticlib"],"crate_types":[]}"#,
                   r#"{"crate_types":[],"crate_types":["staticlib"]}"#,"null","[]"];
    let sources=["link/Cargo.toml","link/./Cargo.toml","link//Cargo.toml/","./link/Cargo.toml",
                 "link/Cargo.toml/.","link\\u002fCargo.toml","dependency","/link/Cargo.toml"];
    for i in 0..1_000_000 {
        let mut line=format!(r#"{{"reason":"compiler-artifact","manifest_path":"{}","target":{},"filenames":[{},{}]}}"#,
            sources[next()%sources.len()],targets[next()%targets.len()],paths[next()%paths.len()],paths[next()%paths.len()]);
        match i%10 {
            0=>line=format!("bad\n{line}\r\n{line}\n"),
            1=>line=line.replace("compiler-artifact","build-script"),
            2=>line=line.replace("target","\\u0074arget"),
            3=>line=line.replace("filenames","filenames\":[\"x.a\"],\"filenames"),
            4=>line.insert_str(1,r#""extra":{"filenames":["first.a"],"crate_types":["staticlib"]},"#),
            5=>line.insert_str(1,&format!(r#""array":{}0{},"#,"[".repeat(i%130),"]".repeat(i%130))),
            6=>{
                let pos = next()%line.len();
                if line.is_char_boundary(pos) { line.insert(pos, (i%128) as u8 as char); }
            }
            7=>line=line.replace("staticlib","staticlib\\n"),
            8=>line=format!("{line}\n{{}}"),
            _=>{}
        }
        assert_eq!(product_archive(&line,manifest),adapted::product_archive(&line,manifest),
                   "input {i}: {line:?}");
        count+=1;
    }
    println!("{count}");
}
