fn activity_host() {
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt, path::Path};
    let src = include_str!(env!("AT_ACTIVITY"));
    for (id,v) in [
        (1,"MainActivity.java"),(2,"res/values"),(3,"res/values/strings.xml"),(4,"AndroidManifest.xml"),
        (5,"aapt2\0compile\0--dir\0res\0-o\0resources.zip"),
        (6,"aapt2\0link\0-I\0@jar\0--manifest\0AndroidManifest.xml\0-o\0unsigned.apk\0resources.zip"),
        (7,"name the Java source "),
        (8,"javac\0--release\08\0-classpath\0@jar\0@sources"),
        (9,"d8\0--release\0--min-api\0@min\0--lib\0@jar\0--output\0.\0@classes"),
        (17,"write Android Activity"),(18,"create Android resources directory"),(19,"write Android string resources"),
        (20,"write Android manifest"),(21,"compile Android resources"),(22,"link Android resources and manifest"),
        (23,"copy a Java source"),(24,"compile the Java Activity"),(25,"compile classes.dex")
    ]{
        for arg in v.split('\0'){assert!(src.contains(arg.trim_start_matches('@')),"{arg}")}
        bytes_case("activity_text",b"",v.as_bytes(),&format!("at_class_text(op: {id},edit dst: dst.as_mut_slice())"),false);
    }
    for label in ["Hello", "Reference", "Exact", "🦀", ""] {
        let xml = xml_for(label);
        bytes_case(
            "activity_text",
            label.as_bytes(),
            xml.as_bytes(),
            "at_strings_xml(label: s,edit dst: dst.as_mut_slice())",
            false,
        );
    }
    let mut total = 0;
    let mut seed = 3241u64;
    for i in 0..1000000 {
        let mut path = Vec::new();
        for _ in 0..i % 13 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            path.extend_from_slice(
                [
                    &b"foo"[..],
                    b"./",
                    b"..",
                    b"/",
                    b"//",
                    b".java",
                    b".java.java",
                    b"\xff",
                    b"\0",
                    b"/.",
                    b"Java",
                    b"aaa.",
                ][((seed >> 32) % 12) as usize],
            );
        }
        let name = Path::new(OsStr::from_bytes(&path))
            .file_name()
            .and_then(|s| s.to_str());
        let span = crate::ffi::at_java_file(&path).unwrap();
        let a = (span >> 32) as usize;
        let b = span as u32 as usize;
        assert_eq!(name.map(str::as_bytes), path.get(a..b), "{path:?}");
        let s = String::from_utf8_lossy(&path);
        let class = s.replace(".java", ".class");
        let mut buf = vec![0; class.len()];
        assert_eq!(
            crate::ffi::at_class_name(s.as_bytes(), &mut buf).unwrap(),
            class.len() as i64,
            "{path:?}"
        );
        assert_eq!(buf, class.as_bytes(), "{path:?}");
        if i < 32 {
            let span = match name {
                Some(name) => {
                    let start = name.as_ptr() as usize - path.as_ptr() as usize;
                    ((start as u64) << 32) | (start + name.len()) as u64
                }
                None => 1 << 32,
            };
            emit(
                "activity_path",
                &path,
                format!("return at_java_file(s)=={span}"),
            );
            bytes_case(
                "activity_path",
                s.as_bytes(),
                class.as_bytes(),
                "at_class_name(source: s,edit dst: dst.as_mut_slice())",
                false,
            );
        }
        total += 1;
    }
    eprintln!("COUNT java_file {total}\nCOUNT class_name {total}");
}
