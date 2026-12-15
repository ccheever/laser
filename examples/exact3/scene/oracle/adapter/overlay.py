"""Install forwarding bodies only in a freshly copied scratch tree."""
import os
from pathlib import Path
src = Path(__file__).resolve().parent
root = Path(os.environ["TMPDIR"])/"integration/scene/src"

def patch(name,start,end,replacement):
    path=root/name
    orig=path.read_text()
    i=orig.index(start)
    j=orig.index(end,i) if end else len(orig)
    path.write_text(orig[:i]+replacement+"\n"+orig[j:])

patch("reorder_payload.rs","pub fn parse_reorder_drop_payload","#[cfg(test)]",
      (src/"payload.rs").read_text())
patch("symbol.rs","        if fit",None,(src/"image.rs").read_text())
patch("revision.rs","        u64::from(self.node)","    }\n}",
      "        scene_k::ffi::scene_node_key(self.node, self.generation).unwrap()")
# Keep the public const function available to const callers. Redirect the
# runtime calls in the encoder and consumer without changing any tests.
for file in ("sides.rs","snapshot.rs","revision.rs"):
    path=root/file
    s=path.read_text()
    path.write_text(s.replace("Header::table_bit(", "crate::scene_runtime_mask("))
with (root/"revision.rs").open("a") as f:
    f.write("\nfn scene_runtime_mask(table:u32) -> u64 {scene_k::ffi::scene_table_bit(table).unwrap()}\n")
