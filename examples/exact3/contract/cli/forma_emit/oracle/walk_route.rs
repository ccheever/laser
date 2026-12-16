let dir = crate::fe::fixture();
let single=dir.join("single\\file");
std::fs::write(&single,"raw").unwrap();
let compare=|p:&Path| {
    let view=|r: std::io::Result<_>|r.map_err(|e|(e.kind(),e.to_string()));
    assert_eq!(view(read_source(p)),view(reference_source(p)), "{p:?}");
};
compare(&single);
compare(&dir.join("missing"));
compare(&dir);
for i in 0..12 {
    let sub=dir.join(format!("nested{i}/leaf"));
    std::fs::create_dir_all(&sub).unwrap();
    std::fs::write(sub.join("Ω.JsOn"),"x".repeat(1024+i)).unwrap();
}
for (name,text) in [(".json","ignore"),("z.JSON","{}"),("nested0\\leaf\\Ω.json","dup"),("x.jsonx","ignore")] {
    std::fs::write(dir.join(name),text).unwrap();
}
#[cfg(unix)]
{
    use std::os::unix::fs::symlink;
    #[cfg(target_os="linux")]
    use std::os::unix::ffi::OsStrExt;
    symlink(&dir,dir.join("cycle.json")).unwrap();
    symlink(&single,dir.join("alias.JSON")).unwrap();
    symlink(dir.join("missing"),dir.join("broken.json")).unwrap();
    #[cfg(target_os="linux")]
    std::fs::write(dir.join(std::ffi::OsStr::from_bytes(b"a\xff.json")),"ok").unwrap();
}
compare(&dir);
let common="é".repeat(crate::fe::PART+3);
std::fs::write(dir.join("nested0/leaf/extra.json"),common.clone()+"1").unwrap();
std::fs::write(dir.join("nested0\\leaf\\extra.json"),common+"2").unwrap();
compare(&dir);
std::fs::write(dir.join("invalid.json"),[0xff]).unwrap();
compare(&dir);
std::fs::remove_dir_all(dir).unwrap();
