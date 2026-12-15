def prepare(pkg, oracle):
    clip = pkg / "src/clipboard.rs"
    text = clip.read_text()
    for name in ("observe", "push", "next", "active_ticket", "finish"):
        text = text.replace("pub fn "+name+"(", "pub fn rust_"+name+"(")
    text = text.replace("let mut writes = Writes::default();", "crate::ah_trace::emit(0,&[],&[]); let mut writes = Writes::default();")
    clip.write_text(text+"\n"+(oracle/"clipboard.rs").read_text())
    path = pkg / "src/http.rs"
    text = path.read_text()
    for name in ("decode_http_headers","encode_http_headers","encode_http_requests",
                 "preload_stands_in","failure_kind_from_wire"):
        text = text.replace("pub fn "+name+"(", "pub fn rust_"+name+"(")
    path.write_text(text+"\n"+(oracle/"http.rs").read_text())
    (pkg/"src/ah_marshal.rs").write_text((oracle/"marshal.rs").read_text())
    with (pkg/"src/lib.rs").open("a") as sink:
        sink.write("mod ah_marshal;\n")
    return ["--lib","--test","apps","--test","deadlines","--test","http_transport"]
