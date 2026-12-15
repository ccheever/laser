def prepare(pkg, oracle):
    clip = pkg / "src/clipboard.rs"
    text = clip.read_text()
    for name in ("observe", "push", "next", "active_ticket", "finish"):
        text = text.replace("pub fn "+name+"(", "pub fn rust_"+name+"(")
    text = text.replace("let mut writes = Writes::default();", "crate::ah_trace::emit(0,&[],&[]); let mut writes = Writes::default();")
    clip.write_text(text+"\n"+(oracle/"clipboard.rs").read_text())
    return ["--lib","clipboard::"]
