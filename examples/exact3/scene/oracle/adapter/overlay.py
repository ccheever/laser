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
patch("walk_stub.rs","        if value.trim()",None,"""
        let images=Role::named("image").is_some();
        match scene_k::ffi::scene_authored(value.as_bytes(),images).unwrap() {
            u32::MAX => {
                let mut dst=vec![0;value.len()+64];
                let end=scene_k::ffi::scene_role_error(value.as_bytes(),&mut dst).unwrap();
                dst.truncate(usize::try_from(end).unwrap());
                Err(String::from_utf8(dst).unwrap())
            },
            v if v==u32::MAX-1 => Ok(None),
            n => Ok(Some(Role::of(n).unwrap())),
        }
    }
}""")

# The image catalogue assigns different Kind discriminants. Scope the two
# core-specific ABI projections to lib.rs and leave images.rs unchanged.
for name in ("read","row_pairs"):
    (root/(name+"_core.rs")).write_text((root/(name+".rs")).read_text())
lib=root/"lib.rs"
lib.write_text(lib.read_text().replace("mod read;",'#[path="read_core.rs"] mod read;')
               .replace("pub mod row_pairs;",'#[path="row_pairs_core.rs"] pub mod row_pairs;'))
patch("read_core.rs","        Some(self.sides.tier(","    }\n", """
        let order=self.row::<PaintOrder>(node);
        let value=scene_k::ffi::scene_tier(host as u32,n.kind,n.flags,
            self.row::<Paint>(node).is_some(),self.row::<ClipRect>(node).is_some(),
            order.map_or(1,|(p,_)|p.rank as u64), order.map_or(0,|(p,_)|p.isolated)).unwrap();
        Tier::of(value)""")
packet=(src.parent/"pairs.rs").read_text().split("    let mut data=vec![];",1)[1].split("    let mut f=OpenOptions",1)[0]
patch("row_pairs_core.rs","    collect_inner(","}\n\n/// Look up", """
    let (t,r,parents,pos)=(held,rev,list_parents,held_pos);
    let mut data=vec![];"""+packet+"""
    let mut scratch=vec![0;data.len()*2];
    let mut rows=vec![0;r.nodes.len()*2];
    let mut reads=[0];
    let count=scene_k::ffi::scene_collect_from_revision(&data,&mut scratch,&mut rows,&mut reads).unwrap();
    rows.chunks_exact(2).take(usize::try_from(count).unwrap())
        .map(|pair|Replace::new(pair[0],pair[1])).collect()
""")
patch("presented_stack.rs","pub(crate) struct PresentedIndex", "#[cfg(test)]\nmod tests",
      (src/"positions.rs").read_text())
patch("pixel_grid.rs","use super::", "#[cfg(test)]\n#[path", (src/"grid.rs").read_text())
