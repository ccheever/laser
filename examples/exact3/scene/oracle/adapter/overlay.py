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

# Tier dispatch is specific to the core catalogue.
(root/"read_core.rs").write_text((root/"read.rs").read_text())
lib=root/"lib.rs"
lib.write_text(lib.read_text().replace("mod read;",'#[path="read_core.rs"] mod read;'))
patch("read_core.rs","        Some(self.sides.tier(","    }\n", """
        let order=self.row::<PaintOrder>(node);
        let value=scene_k::ffi::scene_tier(host as u32,n.kind,n.flags,
            self.row::<Paint>(node).is_some(),self.row::<ClipRect>(node).is_some(),
            order.map_or(1,|(p,_)|p.rank as u64), order.map_or(0,|(p,_)|p.isolated)).unwrap();
        Tier::of(value)""")
packet=(src.parent/"pairs.rs").read_text().split("    let mut data=vec![];",1)[1].split("    let mut f=OpenOptions",1)[0]
patch("row_pairs.rs","    collect_inner(","}\n\n/// Look up",
      "    k_pairs(held,rev,list_parents,held_pos,None,0,None)")
patch("row_pairs.rs","    collect_inner(","}\n\nenum Positions",
      "    k_pairs(held,rev,list_parents,None,Some(lookup),0,None)")
patch("row_pairs.rs","    collect_inner(",None,
      "    k_pairs(held,rev,list_parents,held_pos,None,seed as u32,held_visits)\n}\n"+
      (src/"pair_bridge.rs").read_text().replace("// PACKET",packet))
patch("presented_stack.rs","pub(crate) struct PresentedIndex", "#[cfg(test)]\nmod tests",
      (src/"positions.rs").read_text())
patch("pixel_grid.rs","use super::", "#[cfg(test)]\n#[path", (src/"grid.rs").read_text())
(root/"entry_index.rs").write_text((src/"navigation.rs").read_text())
patch("walk_stub.rs","        if let Some(work)","    }\n}", (src/"counter.rs").read_text())

growth=(src/"capacity.rs").read_text()
layout=root.parent/"codegen_layout.rs"
head=layout.read_text().replace("use std::fmt::Write;","").split("impl<'a> Layout",1)[0]
layout.write_text(head.replace("pub extent: usize,", "pub extent: usize,\n    data:Vec<u8>, sizes:Vec<u64>,")+
                  growth+(src/"layout.rs").read_text())
kotlin=root.parent/"codegen_kotlin.rs"
kotlin.write_text(kotlin.read_text().replace("fields, padding, extent }", "fields, padding, extent, .. }"))

# These build scripts generate source. The adapter only projects the
# already parsed JSON values, supplies writable storage and forwards.
def generator(name, family, targets):
    tys=",".join(["String"]*targets)
    calls=",".join(f"render({i})" for i in range(targets))
    (root.parent/("codegen_"+name+".rs")).write_text(growth+(src/"spec.rs").read_text()+f"""
pub(super) fn generate(table:&serde_json::Value)->({tys}){{
    let data=spec(table,{family});
    let render=|target|{{
        let mut bytes=vec![0;16384];
        loop {{
            let size=scene_k::ffi::scene_generate_{name}(&data,target,&mut bytes).unwrap();
            if size == -1 {{bytes.resize(scene_growth(bytes.len()),0);continue}}
            bytes.truncate(usize::try_from(size).unwrap());
            break String::from_utf8(bytes).unwrap();
        }}
    }};
    ({calls})
}}
""")
generator("exgl",0,3)
generator("shadow",1,3)
generator("motion",2,2)

(root.parent/"native_build.rs").write_text(growth+(src/"native.rs").read_text()+"""
pub fn generate(table:&serde_json::Value,rust:&mut String,swift:&mut String) {
    let packet=native_packet(table,std::env::var_os("CARGO_CFG_EXACT_CANVAS_FIELD_EVENTS").is_some());
    let mut slots=vec![0;packet.len()];
    let mut dst=vec![0;16384];
    for (language,output) in [(false,rust),(true,swift)] {
        loop {
            let n=scene_k::ffi::scene_generate_native(&packet,language,&mut slots,&mut dst).unwrap();
            if n== -1 {dst.resize(scene_growth(dst.len()),0);continue}
            output.push_str(std::str::from_utf8(&dst[..usize::try_from(n).expect("native schema")]).unwrap());
            break
        }
    }
}
""")
(root.parent/"vector_build.rs").write_text((src/"vector.rs").read_text().replace("// SCHEMA",(src/"schema.rs").read_text()))
patch("../build.rs","    fn vectors(&self, table:", "#[cfg(test)]\npub(crate) fn selected_android", (src/"runtime.rs").read_text())

# Keep the declarations generated by K and remove the generated Rust
# implementations. The adapter only packs and unpacks the replay ABI.
import re
def codec(name, marker, packet):
    messages=set()
    for module in ("exgl","motion","shadow"):
        source=(src.parent.parent/(module+".lsrk")).read_text()
        messages.update(re.findall(r'msg: b("[^"]*")',source))
    common=(src/"wire.rs").read_text().replace("/* STATIC K ERRORS */",",".join(sorted(messages)))
    wrapper=root.parent/("forward_"+name+".rs")
    wrapper.write_text(growth+common+"\n"+packet+"\n"+(src/(name+".rs")).read_text())
    path=root.parent/("codegen_"+name+".rs")
    body=path.read_text().replace("break String::from_utf8(bytes).unwrap();",f"""
            let mut source=String::from_utf8(bytes).unwrap();
            if target==0 {{
                source.truncate(source.find("{marker}").expect("codec implementation"));
                source.push_str(include_str!("forward_{name}.rs"));
            }}
            break source;""")
    path.write_text(body)

wire=(src.parent/"wire.rs").read_text()
doc=(src.parent/"exgl.rs").read_text()
codec("exgl","/// Encode a document",doc[doc.index("fn document("):doc.index("fn decode_raw(")])
codec("shadow","fn encode_base64(",wire[wire.index("fn layers("):wire.index("fn encode_bytes(")])
codec("motion","fn validate_easing(",wire[wire.index("fn easing("):wire.index("type Pair=")])

# Test the native tab fixtures through the real inert() method.
for module in ("read.rs","read_core.rs"):
    expr="        self.inert_reading(node, None, self.authored_inert != 0)"
    patch(module,expr,"    }\n", """        #[cfg(not(exact_native))]
        {self.inert_reading(node,None,self.authored_inert!=0)}
        #[cfg(exact_native)]
        {
"""+(src/"inert.rs").read_text()+"        }")

# Expose the private method only in the scratch image library. Use the
# untouched Rust counter from the pinned source as the example's oracle.
with (root/"images.rs").open("a") as f:
    f.write("""
#[doc(hidden)]
pub fn scene_audit_count(initial:[usize;3])->[usize;3] {
    let counts=core::cell::Cell::new(initial);
    Facts{work:Some(&counts)}.count_input();
    counts.get()
}
""")
example=root.parent/"images/examples"
example.mkdir(exist_ok=True)
(example/"scene_forwarding.rs").write_text((src/"exercise.rs").read_text())
stock=Path(os.environ["RUST_TREE"])/"scene/src/walk_stub.rs"
Path(os.environ["TMPDIR"],"stock-facts.rs").write_text(stock.read_text().split("impl Role")[0])

# Keep the clone-based test reference independent. Its original predicates
# remain available only to snapshot_reference_tests.rs.
patch("snapshot.rs","        let (h, held, whole)", "        let (roots, items, rows)", """
        let h=&r.header;
        let whole=h.whole!=0;
        let removed=r.removals.iter().flat_map(|x|[x.table as u64,x.key]).collect::<Vec<_>>();
        let (empty,removal_mask)=self.published(r,&removed,false)?;
        if empty {
            self.header=*h;
            return Ok(());
        }
""")
patch("snapshot.rs","        let gone = self.removed(", "        // A whole snapshot is checked",
      "        let gone=self.membership(&removed,&items,whole)?;")
patch("snapshot.rs","    /// Advance a Canvas-only", "    /// The nodes a change removes",
      (src/"publication.rs").read_text())
patch("snapshot.rs","    /// A node's generation never", "    fn generations(", "    #[cfg(test)]")
patch("snapshot.rs","/// `Snapshot::apply`'s header checks",
      "#[cfg(test)]\n#[test]\nfn a_retained_modal","")
