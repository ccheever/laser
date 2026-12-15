#[cfg(not(adapter))]
include!(env!("FS_WINDOWS_MODULE"));
#[cfg(adapter)]
#[path = "adapter/windows.rs"]
mod reference;
use reference::*;

pub fn cases() {
    let names = [
        "",
        ".",
        "..",
        "CON",
        "con.png",
        "PRN.txt",
        "AUX",
        "NUL",
        "CLOCK$",
        "COM1",
        "LPT9.png",
        "COM¹.png",
        "LPT²",
        "COM³",
        "a:b",
        "a/b",
        "a\\b",
        "a.",
        "a ",
        "a?",
        "a*",
        "a\0",
        "a\n",
        "Screenshot 2026-11-17 142307.png",
        "COM10.png",
        "写真.png",
        "\u{7f}",
        "\u{85}",
        "<",
        "a|b",
        "a\"b",
    ];
    for (i, s) in names
        .into_iter()
        .chain([
            &*"x".repeat(256),
            &*"📸".repeat(128),
            &*"x".repeat(255),
            &*"Ā".repeat(255),
        ])
        .enumerate()
    {
        let n = match validate_name(s) {
            Ok(()) => 0,
            Err(e) if e.to_string() == "filesystem name too long" => 2,
            Err(_) => 1,
        };
        println!("pub fn test_efs_leaf_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn efs_validate_name({})=={n}", super::bytes(s.as_bytes()));
    }
    let mut i = 0;
    for attr in [0, 0x10, 0x1000, 0x40000, 0x400000, 0x80] {
        let mut probes = vec![(attr, 0), (attr, 0xa000000c)];
        probes.extend(
            [0xa0000003, 0xa000000c, 0x20000000, 0x80000017]
                .into_iter()
                .chain((0..=15).map(|k| 0x9000001a | (k << 12)))
                .map(|tag| (attr | 0x400, tag)),
        );
        println!("pub fn test_efs_recall_{attr}() -> bool:\n\tfacets no_gc");
        for (a, t) in probes {
            let code = open_known(1, a, t, |_| Ok(2)).unwrap_or(0);
            assert_eq!(code != 0, known_entry(a, t));
            println!("\tif efs_open_known(attributes: {a},tag: {t})!={code}: return false");
        }
        println!("\treturn true");
    }
    for path in [
        r"c:\a\.\..\x",
        "C:/",
        "c:/a/b/",
        "z:/a///b/c/d",
        r"\\?\d:\ok",
        "D:/../x",
        "D:/CON",
        "a:/\u{7f}",
        "c:x",
        "/unix",
        "app:/data/f",
        "",
        "d:/写真",
        "c:/./\u{7f}",
        "c:/ok/\u{7f}",
        "c:/CON/\u{7f}",
    ] {
        for normalize in [false, true] {
            let arg = super::bytes(path.as_bytes());
            println!("pub fn test_efs_drive_{i}() -> bool:\n\tfacets no_gc, fuel\n\tvar buf: FixedArray[u8,128]=fixed_new()\n\tlet n=efs_windows_path(s: {arg},normalize: {normalize},edit dst: buf.as_mut_slice())");
            match NativePath::parse(path, normalize) {
                Err(e) => {
                    let kind = match e.to_string().as_str() {
                        "not a relative filesystem name" => 1,
                        "filesystem name too long" => 2,
                        "path must be a fully qualified local drive path" => 3,
                        "path escapes its drive root" => 4,
                        "native filesystem names cannot contain controls" => 6,
                        _ => panic!("{e}"),
                    };
                    println!("\treturn (n>>32)=={kind}");
                }
                Ok(v) => {
                    let spelling = format!("{}:/{}", v.drive as char, v.parts.join("/"));
                    println!("\tif n!={} or not gr_eq(a: buf.as_slice().take(as_u32(n)),b: {}): return false",spelling.len(),super::bytes(spelling.as_bytes()));
                    for j in 0..=v.parts.len() {
                        println!("\tif efs_windows_prefix(s: buf.as_slice().take(as_u32(n)),count: {j})!={}: return false",3+v.parts[..j].join("/").len());
                    }
                    let data = v.grant_components().join("\0");
                    println!("\tvar dst: FixedArray[u8,128]=fixed_new()\n\tlet m=efs_grant_components(s: buf.as_slice().take(as_u32(n)),edit dst: dst.as_mut_slice())\n\treturn m=={} and gr_eq(a: dst.as_slice().take(m),b: {})",data.len(),super::bytes(data.as_bytes()));
                }
            }
            i += 1;
        }
    }
}
