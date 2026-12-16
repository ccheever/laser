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
        part("/// One display-link update", "/// How a layer's presentation"),
        part("/// How a layer's presentation", "pub(super) use ffi::Claim"),
        part("#[derive(Default)]\npub(super) struct Slot", "    #[cfg(debug_assertions)]\n    fn probe"),
        "}",part("pub(super) enum Paced", "    pub fn metal_pacing"),"}",
        "impl MetalDevice {",part("    pub(super) fn pacer(&self, surface:", "    pub fn presentations("),
        part("    pub fn pacing_probe(", "/// Weak references"),
        "" if "fn wait_slice(" in s else ("fn wait_slice(left: Duration)->Duration {"+
            part("left.min(Duration::from_millis(", "\n", s).split(")))")[0]+"))}"),
        part("fn frame_rate(", "#[cfg(any(target_os",link),
        "impl PacingProbe {",part("    pub fn alive(&self)", "\n}",s),"}",
    ])

faults = [
    ("s[3]!=0 and flag", "s[3]!=0"),
    ("if kind>4: return 2","if kind>=4: return 2"),
    ("if reply!=setter","if reply==setter"),
    ("row.rate_bits=rate","row.rate_bits=0"),
    ("if has_latency:","if not has_latency:"),
    ("if op==2: loan.serial=serial","if op==1: loan.serial=serial"),
    ("if old.run==0: return 0","if old.run==0: return 1"),
    ("if retained: next.drawable=1","if retained: next.drawable=0"),
    ("reason.len<marker.len", "reason.len<=marker.len"),
    ("kind==2 and probe","kind==2 or probe"),
    ("if fault: return 4","if fault: return 3"),
    ("job.kind>5","job.kind>=5"), ("request.ticket+1","request.ticket+2"),
    ("if updated or left_ns==0","if updated and left_ns==0"),
    ("op==1282 or op==1283","op==1282 or op==1284"),
    ("answer.generation!=request.generation","answer.generation==request.generation"),
    ("request.start=2","request.start=1"), ("return 1000000000","return 1000000001"),
    ("if not drawable:", "if drawable:"), ("height==as_u64(h)", "height!=as_u64(h)"),
    ("bits>=0x3f800000","bits>0x3f800000"),("range[2]=rate","range[2]=0"),
    ("s[2]>=4","s[2]>4"),("s[7]!=argument","s[7]==argument"),
    ("s[4]!=argument","s[4]==argument"),("s[6]=now","s[6]=0"),
    ("s[8]=gm_pacing_next(value: s[8])","s[8]=gm_pacing_next(value: s[4])"),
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
                   if not (row.startswith(("gm_test_slot(op: 4,", "gm_test_slot(op: 1,")) and "flag: false" in row))

def thread(root):
    link=(root/"src/ffi/link.rs").read_text()
    header=link[link.index("impl LinkControl {"):link.index("    fn send(&self")]
    control=link[link.index("    /// A link whose thread has ended"):link.index("/// A weak reference to the link")]
    binding=link[link.index("#[allow(unsafe_code"):link.index("impl LinkControl {")] if "mod gm_pacing_jobs" in link else ""
    config=link[link.index("#[derive(Clone, Copy, Debug)]\npub(crate) struct LinkConfig"):link.index("define_class!(")]
    if binding:
        from pathlib import Path
        config+=Path("oracle/mail-fixture.rs").read_text()
    else:
        config+="""
type Scheduled=LinkConfig;
fn wire(job:Job)->Job {job}
fn plan(c:LinkConfig)->LinkConfig {c}
fn unpack(c:LinkConfig)->LinkConfig {c}
"""
    return (binding+header+control+config +
            link[link.index("fn pacing_thread("):link.index("impl LinkThread {")])

def limits(work,run,variant,env=None):
    rows=""
    for level in ("no","yes"):
        target=work if variant=="stock" else work/"audit"
        exe=target/("limit-"+variant+"-"+level)
        link=[] if variant=="stock" else ["-L",work,"-lstatic=candidate"]
        run(["rustc","--edition=2024",*flags,"--cfg","limits","-C","overflow-checks="+level,
             target/"reference.rs",*link,"-o",exe],exe.name+"-build.log",env=env)
        rows+=run([exe,level],exe.name+".log",env=env)
    assert len(rows.splitlines())==22 and rows.count("panic: true")==9
    return rows
