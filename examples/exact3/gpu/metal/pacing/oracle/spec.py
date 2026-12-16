flags=["--cfg","test","-C","debug-assertions=yes"]
def source(root):
    s=(root/"src/pacing.rs").read_text()
    link=(root/"src/ffi/link.rs").read_text()
    def part(start,end):
        i=s.index(start)
        return s[i:s.index(end,i)]
    tests=(root/"src/pacing_tests.rs").read_text()
    seed=tests[tests.index("#[derive(Clone, Copy, Debug, Default"):tests.index("/// Where the seed")]
    return ("mod pacing_tests {"+seed+"#[derive(Default)] pub struct Hold;}"+part("pub(super) const IDLE_UPDATES", "///",)+
            part("pub(super) fn validate_latency", "pub(super) use ffi::Claim")+
            part("#[derive(Default)]\npub(super) struct Slot", "    /// On the pacing thread, last:")+"}\n"+
            link[link.index("fn frame_rate("):link.index("#[cfg(any(target_os",link.index("fn frame_rate("))])
faults=[("if not drawable:","if drawable:"),("height==as_u64(h)","height!=as_u64(h)"),("bits>=0x3f800000","bits>0x3f800000"),("range[2]=rate","range[2]=0"),
        ("s[2]>=4","s[2]>4"),("s[7]!=argument","s[7]==argument"),
        ("s[4]!=argument","s[4]==argument"),("s[6]=now","s[6]=0"),
        ("s[8]=s[8]+1","s[8]=s[8]+2")]

def host_filter(rows):
    return "".join(row for row in rows.splitlines(True)
                   if not (row.startswith("gm_test_slot(op: 4,") and "flag: false" in row))
