from pathlib import Path
import re,sys
src=Path(sys.argv[1])/"src"
file=src/"lib.rs"
s=file.read_text().replace("#![forbid(unsafe_code)]","#![deny(unsafe_code)]")
s=re.sub(r'impl Refused \{.*?\n\}',"",s,flags=re.S)
s=s[:s.index("/// The id of a checkpoint")] + s[s.index("/// A published scene"):]
s=s.replace("*n == 0","k::sa_is_zero(*n as u64).unwrap()")
file.write_text(s+"\n"+Path("oracle/adapter/api.rs").read_text())
file=src/"record.rs"
s=file.read_text()
s=s[:s.index("fn absent(")]+s[s.index("/// A turn \x60why\x60 cites"):]
s=s[:s.index("impl Cited {")]+s[s.index("/// How a request settled"):]
s=s[:s.index("impl Display for Why")]
file.write_text(s+Path("oracle/adapter/display.rs").read_text())

# These structs are transport types. Generate the fields from the two
# canonical K schemas, without reading any declarations from handles.rs.
schemas = Path("handles.lsrk").read_text()
names = {"40":"WorkHandle", "41":"OpenVerdict"}
types = {**names, "01":"String", "02":"u64", "06":"serde_json::Value",
         "99":"Vec<exact_session_host::Diagnostic>"}
bindings = [Path("oracle/adapter/handles.rs").read_text()]
for tag, name in names.items():
    schema = {"40":"SA_WORK", "41":"SA_VERDICT"}[tag]
    row = re.search(r'const '+schema+r': Slice\[u8\]=b"([^"]+)"',schemas)[1]
    fields = []
    for slot, entry in enumerate(row.split(), 1):
        key, mode, kind = re.fullmatch(r'(\w+)([=?])(\d+)',entry).groups()
        ty = types[kind]
        if mode=="?":
            ty = f"Option<{ty}>"
        extract = "unwrap_or_default" if mode=="?" else "unwrap"
        fields.append(f"{slot} {key}: {ty} => {extract}")
    bindings.append(f'transport!({tag}, {name}, "struct {name} with {len(fields)} elements", '+", ".join(fields)+");")
(src/"handles.rs").write_text("\n".join(bindings)+"\n")
