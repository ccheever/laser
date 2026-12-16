link=True
generated=True
batch=2
def source(root):
    s=(root/"src/archive.rs").read_text()
    h=(root.parent/"manifest/src/hash.rs").read_text()
    return (h[h.index("pub fn sha256("):h.index("/// Versioned, little-endian")] +
            s[s.index("pub(super) struct Saved {"):s.index("impl Archive {")].replace("pub(super) struct Saved", "struct Saved") +
            s[s.index("const MAGIC:"):s.index("struct Scratch(")] +
            s[s.index("fn envelope("):s.index("/// A loaded archive and")] +
            s[s.index("struct Origin {"):s.index("impl Restored")] +
            s[s.index("fn publish("):s.index("/// Why an archive was not saved.")])

faults=[("record[73]=as_u8(families>>8)","record[73]=as_u8(families>>7)"),
        ("output[40+i]=data[i]","output[39+i]=data[i]"),
        ("if bytes.len<72","if bytes.len<=72"),
        ("if bytes[n+i]!=hash[i]","if bytes[n+i]==hash[i]")]

faults += [("dev==nowdev and ino==nowino","dev==nowdev or ino==nowino"),("if previous==8: return 0","if previous==8: return 18")]
faults += [("0..<32:\n\t\tif bytes[8+i]", "0..<31:\n\t\tif bytes[8+i]")]

extra_faults=[("gm_revision.lsrk", a, b) for a,b in [
    ("not same_path","same_path"), ("0..<32","0..<31"), ("0..<8","0..<7"),
    ("if current.len==0", "if current.len!=0")]]

from ownership import check as ownership
