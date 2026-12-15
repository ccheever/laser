"""Add one fixture per Rust variant, including raw NaN and absent options."""
from schema import definitions
from pathlib import Path
import gzip,sys

def sample(i, ty):
    if ty=='f64': return 0xfff8000000000001+i
    if ty=='bool': return 1
    if ty in ('i32','usize','u32') or ty.startswith("Option<"): return 0xffffffff
    if ty=='u16': return 65535
    return 17+i

lines=Path("answers.tsv").read_bytes()
for t,name,variants in definitions():
    for tag,(v,style,fields) in enumerate(variants):
        values=','.join(str(sample(i,ty)) for i,(_,ty) in enumerate(fields))
        lines+=f"row\t{t}\t{tag}\t{values}\n".encode()
path=Path(__file__).with_name('vectors.tsv.gz')
if sys.argv[1:] == ['save']:
    path.write_bytes(gzip.compress(lines,mtime=0))
else:
    assert gzip.decompress(path.read_bytes())==lines,"Rust answers differ from vectors"
print(len(lines.splitlines()),"vectors")
