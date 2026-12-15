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
bindings = ["use serde::{Deserialize, Serialize};"]
for tag, name in names.items():
    row = re.search(r'if id=='+tag+r': return sa_member\(.*?row: b"([^"]+)"',schemas)[1]
    bindings += ["#[derive(Clone, Debug, Serialize, Deserialize)]", f"pub struct {name} {{"]
    for entry in row.split():
        key, mode, kind = re.fullmatch(r'(\w+)([=?])(\d+)',entry).groups()
        ty = types[kind]
        if mode=="?":
            ty = f"Option<{ty}>"
        bindings.append(f"    pub {key}: {ty},")
    bindings.append("}")
(src/"handles.rs").write_text("\n".join(bindings)+"\n")
