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

# Generate calls to foreign trait methods from K field metadata.
# Use the original public declarations only for the consumer ABI.
schemas = Path("handles.lsrk").read_text() + Path("schema.lsrk").read_text()
names = {"40":"WorkHandle", "41":"OpenVerdict", "58":"Revisions", "59":"Written",
         "69":"Issued", "70":"Cited", "71":"Settled", "73":"Requested",
         "76":"Stated", "78":"Absent", "10":"Request", "35":"Reply", "38":"Refused",
         "50":"EditRefused", "51":"EditedStyle", "52":"EditPlace", "53":"Called"}
types = {**names, "01":"String", "02":"u64", "03":"bool", "06":"serde_json::Value",
         "11":"Op", "33":"Code", "36":"Result<Answer, Refused>", "63":"Vec<String>",
         "55":"Input", "56":"Handler", "72":"How", "80":"(Cited, Written)",
         "81":"Vec<Cited>", "82":"Vec<Excluded>", "99":"Vec<exact_session_host::Diagnostic>"}
bindings = [Path("oracle/adapter/handles.rs").read_text()]
for tag, name in names.items():
    schema = {"40":"SA_WORK", "41":"SA_VERDICT"}.get(tag, "SA_ROW_"+tag)
    row = re.search(r'const '+schema+r': Slice\[u8\]=b"([^"]+)"',schemas)[1]
    fields, declaration = [], []
    for slot, entry in enumerate(row.split(), 1):
        key, mode, kind = re.fullmatch(r'(\w+)([=?])(\d+)',entry).groups()
        ty = {("52","02"):"usize", ("53","02"):"Ticket"}.get((tag,kind),types[kind])
        if mode=="?":
            ty = f"Option<{ty}>"
        extract = "unwrap_or_default" if mode=="?" else "unwrap"
        fields.append(f"{slot} {key}: {ty} => {extract}")
        declaration.append(f"pub {key}: {ty},")
    if tag in ("40","41"):
        visit = "sa_visit"
        bindings.append(f"#[derive(Clone, Debug)] pub struct {name} {{ "+" ".join(declaration)+" }")
    else:
        visit = "sa_struct"
        file = src/("record.rs" if int(tag)>=54 else "lib.rs")
        text, count = re.subn(r', Serialize, Deserialize(\)\]\npub struct '+name+r' \{)',r'\1',file.read_text())
        assert count==1, name
        file.write_text(text)
    bindings.append(f'transport!({visit}, {tag}, {name}, "struct {name} with {len(fields)} elements", '+", ".join(fields)+");")
(src/"handles.rs").write_text("\n".join(bindings)+"\n")
