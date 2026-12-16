"""Compare the real generated bindings with Rust, including the persistent owner."""
from pathlib import Path
import os
import re


def owner_probes(run, dest):
    wrappers = (dest/"tickets.rs").read_text()
    pattern = r"^    pub fn r#(\w+)\(.*?\) -> Result<.*?> \{"
    entries = re.findall(pattern, wrappers, flags=re.M)
    assert entries
    wrappers = re.sub(pattern, lambda m: m[0]+
        f'\nif std::env::var("RESIDENT_SKIP").as_deref()==Ok("{m[1]}") {{return Ok(Default::default())}}',
        wrappers, flags=re.M)
    (dest/"owner_probe.rs").write_text(wrappers+"\n"+Path("oracle/adapter/owner_probe.rs").read_text())
    run("rustc","--edition=2021","owner_probe.rs","-Lnative=.","-lstatic=tickets")
    run("./owner_probe")
    for name in entries:
        p = run("env","RESIDENT_SKIP="+name,"./owner_probe",check=False)
        assert p.returncode and "assertion" in p.stderr, name
    return entries


def generated(run, dest, count):
    tree = Path(os.environ["RUST_TREE"])/"session"
    state = (tree/"src/state.rs").read_text()
    def item(path, start):
        s = (tree/path).read_text()
        at = s.index(start)
        return s[at:s.index("\n}", at)+2]
    mount = state[state.index("#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]\npub(super) struct MountKey"):
                  state.index("impl MountKey {")]
    start = state.index("target\n            .strip_prefix", state.index("    fn style_trace("))
    select = state[start:state.index(".or_else",start)]
    # Only visibility changes. Rust retains its own derived Ord and both set differences.
    mount = mount.replace("    address:", "    pub address:").replace("    keys:", "    pub keys:").replace("fn delta(", "pub fn delta(")
    index = Path("oracle/adapter/index.rs").read_text()
    defs = [
        'mod resident_k { include!("resident.rs"); pub mod tickets { include!("tickets.rs"); } }',
        item("src/lib.rs","pub(crate) fn digest("),
        "fn selector_id(target: &str) -> Option<u32> {"+select+"}",
        item("api/src/lib.rs","pub fn parse_checkpoint("),
        "mod reference { use super::*;\n"+mount+"}\n",
        "mod adapter { use super::*; use reference::Mounts;\n"+
        Path("oracle/adapter/mounts.rs").read_text().replace("fn delta(", "pub fn delta(")+"}\n",
        "type Ticket = u64;",
        index[:index.index("impl<C> ResidentPayloads")],
        Path("oracle/generated.rs").read_text(),
    ]
    (dest/"generated.rs").write_text("\n".join(defs))
    run("rustc","--edition=2021","-Awarnings","-O","generated.rs","-Lnative=.","-lstatic=resident","-lstatic=tickets")
    p = run("./generated",str(count))
    inputs, floats, maximum = map(int,p.stdout.split())
    assert inputs == count and floats == count*3 and maximum >= 1048576
    print("Generated comparisons per entry",inputs,"viewport vectors",floats,flush=True)
    return dict(seed="f58ac9bc12b53d71", inputs_per_entry=inputs,
                entries=["sa_parse","ses_resident_selector","ses_resident_is_call",
                         "ses_resident_needs_layout","ses_resident_file_check","ses_resident_preimage","ses_resident_digest",
                         "ses_resident_advance","ses_resident_absorb","ses_resident_checkpoint","ses_resident_locate",
                         "ses_resident_mount_delta","ticket index and queue trace","engine registry trace"],
                viewport_bits=floats, long_byte_loan=maximum)
