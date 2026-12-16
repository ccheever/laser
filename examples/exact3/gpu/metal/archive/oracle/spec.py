link=True
generated=True
batch=2
def source(root):
    s=(root/"src/archive.rs").read_text()
    h=(root.parent/"manifest/src/hash.rs").read_text()
    # Feed complete blocks repeatedly to the pinned compression routine.
    # Keep its initial state and its entire finalization, with a u64 byte
    # counter in place of the length of a single contiguous allocation.
    large=("fn repeated_hash(blocks: &[u8], repeats: usize, data: &[u8]) -> [u8;32] {"+
           h[h.index("    let mut state = ["):h.index("    let mut blocks = data.chunks_exact")]+
           """    let total = blocks.len() as u64 * repeats as u64 + data.len() as u64;
    assert_eq!(blocks.len()%64,0);
    for _ in 0..repeats {
        for b in blocks.chunks_exact(64) { compress(&mut state,b); }
    }
"""+h[h.index("    let mut blocks = data.chunks_exact"):h.index("fn compress(")].replace("data.len() as u64","total"))
    return (large + h[h.index("pub fn sha256("):h.index("/// Versioned, little-endian")] +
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
extra_faults += [("digest.lsrk",a,b) for a,b in [
    ("  if n>=56:", "  if n>56:"), ("return prior+as_u64(data.len)", "return as_u64(data.len)"),
    ("header[40+i]=gpu[i]","header[39+i]=gpu[i]"), ("if total<72:", "if total<=72:"),
    ("and seal.eq_at(0,expected)", "or seal.eq_at(0,expected)")]]
