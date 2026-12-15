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
