"""Extract complete reference bodies. Only the host loans are doubles."""
flags = ["--cfg", "test", "-C", "debug-assertions=yes"]

def source(root):
    s = (root/"src/pacing.rs").read_text()
    link = (root/"src/ffi/link.rs").read_text()
    def part(start, end, text=s):
        i = text.index(start)
        return text[i:text.index(end, i)]
    tests = (root/"src/pacing_tests.rs").read_text()
    seed = part("#[derive(Clone, Copy, Debug, Default", "/// Where the seed", tests)
    return "\n".join([
        "pub(crate) mod pacing_tests {"+seed+"#[derive(Default)] pub struct Hold;}",
        part("pub(super) const LINK_ABSENT", "/// One display-link update"),
        part("pub(super) const INSTRUMENT_FRAMES", "/// One presented"),
        part("/// How a layer's presentation", "pub(super) use ffi::Claim"),
        part("#[derive(Default)]\npub(super) struct Slot", "    #[cfg(debug_assertions)]\n    fn probe"),
        "}",part("pub(super) enum Paced", "    pub fn metal_pacing"),"}",
        part("fn frame_rate(", "#[cfg(any(target_os",link),
        "impl PacingProbe {",part("    pub fn alive(&self)", "\n}",s),"}",
    ])

faults = [
    ("if not drawable:", "if drawable:"), ("height==as_u64(h)", "height!=as_u64(h)"),
    ("bits>=0x3f800000","bits>0x3f800000"),("range[2]=rate","range[2]=0"),
    ("s[2]>=4","s[2]>4"),("s[7]!=argument","s[7]==argument"),
    ("s[4]!=argument","s[4]==argument"),("s[6]=now","s[6]=0"),
    ("s[8]=s[8]+1","s[8]=s[8]+2"),
    ("if slot.fault!=0: return 0","if slot.fault==0: return 0"),
    ("if slot.detached==0:", "if slot.detached!=0:"),
    ("slot.stopping=1","slot.stopping=0"),
    ("if slot.fault!=0: return 3","if slot.fault!=0: return 0"),
    ("if slot.awaiting_resize==0","if slot.awaiting_resize!=0"),
    ("if report!=0: return 1","if report==0: return 1"),
    ("if left_ns>5000000","if left_ns>5000001"),
    ("if report==1: return GmPacing","if report==2: return GmPacing"),
    ("if metal: return 0","if ca: return 0"),
    ("if pending: count=2","if pending: count=1"),
    ("return 600","return 599"),
]

def host_filter(rows):
    return "".join(row for row in rows.splitlines(True)
                   if not (row.startswith("gm_test_slot(op: 4,") and "flag: false" in row))

