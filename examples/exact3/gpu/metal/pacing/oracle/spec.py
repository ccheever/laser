link=True
shared=["gm_visitors.lsrk","rows.lsrk"]
flags=["--cfg","test","-C","debug-assertions=yes"]
def source(root):
    s=(root/"src/pacing.rs").read_text()
    link=(root/"src/ffi/link.rs").read_text()
    def part(start,end):
        i=s.index(start)
        return s[i:s.index(end,i)]
    tests=(root/"src/pacing_tests.rs").read_text()
    seed=tests[tests.index("#[derive(Clone, Copy, Debug, Default"):tests.index("/// Where the seed")]
    selected=part("let use_ca_link = !available && ca_available;", "            s.fall_back(LINK_ABSENT)") if "fn choose_source(" not in s else ""
    source_fn=("fn choose_source(available:bool,ca_available:bool)->u32 {"+selected+
               "0 } else if use_ca_link {2} else {1} }") if selected else ""
    return ("mod pacing_tests {"+seed+"#[derive(Default)] pub struct Hold;}"+
            part("pub(super) const IDLE_UPDATES", "///")+
            part("#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum Pacing","/// Validates")+
            part("pub(super) fn validate_latency", "impl Pending {")+
            part("#[derive(Default)]\npub(super) struct Slot", "    /// Waits at most `bound` for the pacing")+"}\n"+
            part("pub(super) struct Pacer", "impl Pacer {")+"impl Pacer {\n"+
            part("    fn next(&self,", "    /// Retires the pending drawable")+
            part("    pub fn detached(&mut self)", "    /// Waits at most `bound` for [")+
            part("    pub fn orphan(&self,","    #[cfg(debug_assertions)]")+"}\n"+
            part("pub(super) enum Paced","impl MetalDevice {")+
            source_fn+link[link.index("fn frame_rate("):link.index("#[cfg(any(target_os",link.index("fn frame_rate("))])
faults=[("bits>=0x3f800000","bits>0x3f800000"),("range[2]=rate","range[2]=0"),
        ("s[2]>=4","s[2]>4"),("s[7]!=argument","s[7]==argument"),
        ("s[4]!=argument","s[4]==argument"),("s[6]=now","s[6]=0"),
        ("s[8]=s[8]+1","s[8]=s[8]+2")]

def host_filter(rows):
    return "".join(row for row in rows.splitlines(True)
                   if not (row.startswith("gm_test_slot(op: 4,") and "flag: false" in row))

extra_faults=[("gm_detach.lsrk",before,after) for before,after in [
    ("if metal: return 1","if metal: return 0"),
    ("if kind!=2","if kind==2"),
    ("if not reported: return 0","if not reported: return 1"),
    ("if pending and not resizing","if pending or not resizing"),
    ("if cached: return 1","if cached: return 0"),
    ("if reported: return 4","if reported: return 5"),
    ("if finished: return 5","if finished: return 0")]]

from ownership import check as ownership
