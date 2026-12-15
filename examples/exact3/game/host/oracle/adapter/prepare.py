"""Replace ported bodies in a private workspace. Preserve types and test modules."""
from pathlib import Path

here = Path(__file__).resolve().parent
host = here.parent.parent
root = Path("integrated")
src = root / "host/src"


def read(name):
    return (src / name).read_text()


def shim(name):
    return (here / name).read_text()


def write(name, text):
    (src / name).write_text(text)


def inline(original):
    return original[original.index("#[cfg(test)]"):]


lib = read("lib.rs")
public = lib[:lib.index("impl Origin {")].replace("mod placement;", "").replace("pub use placement::place;", "")
public = public.replace("inputs: Counts::default(),", """inputs: {
                let c = k::gh_failed_counts().unwrap();
                Counts { admitted: c.admitted as _, clamped: c.clamped as _ }
            },""")
write("lib.rs", public + shim("bridge.rs") + lib[lib.index("#[cfg(all(test, debug_assertions))]"):])
queue = read("queue.rs")
write("queue.rs", queue[queue.index("/// Ordinary input"):queue.index("/// Inputs awaiting")] + shim("queue.rs"))
write("record.rs", shim("record.rs"))
write("placement.rs", shim("placement.rs"))
view = read("view.rs")
write("view.rs", view[:view.index("impl ViewFacts")] + shim("view.rs"))
scale = read("scale.rs")
write("scale.rs", scale[:scale.index("impl RenderScale")] +
      scale[scale.index("/// Maximum queued"):scale.index("impl WorldHaptic")] + shim("scale.rs") + inline(scale))
anchors = read("anchors.rs")
write("anchors.rs", anchors[:anchors.index("/// Projects ")] +
      anchors[anchors.index("/// Compact"):anchors.index("impl AnchorTable")] + shim("anchors.rs") + inline(anchors))

# Isolate the compiler-generated unsafe FFI from the forbid(unsafe_code) crate.
binding = root / "binding"
(binding / "src").mkdir(exist_ok=True, parents=True)
(binding / "Cargo.toml").write_text("""[package]
name = "laser-host-binding"
version = "0.1.0"
edition = "2021"
""")
(binding / "src/lib.rs").write_text("""include!("../../../kapi/api.rs");
#[link(name="api", kind="static", modifiers="-bundle")]
unsafe extern "C" {}
""")
with (root / "host/Cargo.toml").open("a") as f:
    f.write('laser-host-binding = { path = "../binding" }\n')
lock = root / "Cargo.lock"
lock.write_text(lock.read_text().replace(' "exact-gpu-device",',' "exact-gpu-device",\n "laser-host-binding",',1)
                + '[[package]]\nname = "laser-host-binding"\nversion = "0.1.0"\n')
