from pathlib import Path
from overlay_tools import binding, replace, section, controls


def overlay(tree):
    root=tree/"metal/src"
    p=root/"resources.rs"
    section(p,"    fn finish_pipelines(", "fn sampler(",Path("resources/oracle/adapter/batch.rs").read_text())
    section(p,"        for &b in bytes {","    fn finish(&self)", """        for part in bytes.chunks(u32::MAX as usize) {
            self.0=gm_resources::gm_resources_bytes(self.0,part).unwrap();
        }
    }
    fn write_u32(&mut self,i:u32){
        self.0=gm_resources::gm_resources_word(self.0,i).unwrap();
    }""")
    p.write_text(p.read_text()+binding("resources"))
    p=root/"indirect.rs"
    def read(name):
        return Path(f"resources/oracle/adapter/{name}.rs").read_text()
    section(p,"    pub fn acquire(", "    pub fn clear(",read("pool"))
    section(p,"    if draw_count == 0", "    let pipeline = device",read("reserve"))
    section(p,"fn index_bytes(", "/// Scans",binding("resources"))
    replace(p,"(*size / index_bytes(*format)).min(u32::MAX as u64) as u32",
            "gm_resources::gm_resources_limit(*format==IndexFormat::Uint32,*size).unwrap()")


def bypass(tree,cargo,run):
    root=tree/"metal/src"
    p=root/"resources.rs"
    saved=p.read_text()
    source=Path(__import__("os").environ["RUST_TREE"]+"/gpu/metal/src/resources.rs").read_text()
    old=source[source.index("#[derive(Default)]"):source.index("pub(super) type Map")]
    try:
        p.write_text(saved+"""
#[cfg(test)] mod stock_hash {use super::*;\n"""+old+"""}
#[test]
fn gm_compare_map_hash(){
    let mut a=FxHasher::default();
    let mut b=stock_hash::FxHasher::default();
    a.write(b"Gpu");b.write(b"Gpu");assert_eq!(a.finish(),b.finish());
    a.write_u32(7);b.write_u32(7);assert_eq!(a.finish(),b.finish());
}
""")
        name="gm_compare_map_hash"
        assert name+" ... ok" in run(cargo(tree,"--lib",name),"resource-baseline.log")
        hashes=controls(tree,cargo,run,"hash",[
            ("resources.rs",anchor,"        return;","lib",name)
            for anchor in ["        for part in bytes.chunks", "        self.0=gm_resources::gm_resources_word"]])
    finally:
        p.write_text(saved)
    return hashes+controls(tree,cargo,run,"pipeline",[
        ("resources.rs","        let mut op=gm_resources::gm_resources_batch",
         '        return Err(Refusal{command_index:0,reason:"skip pipeline".into()});',"registration","archive_does_not_publish_a_pipeline_from_an_aborted_batch")])+controls(tree,cargo,run,"resources",[
        ("indirect.rs",anchor,early,"indexed_indirect",test) for anchor,early,test in [
            ("        let mut lengths=[0;POOL_SLOTS]", "        return (3,4096);", "steady_indexed_indirect_frames_make_zero_allocations"),
            ("    let plan=gm_resources::gm_resources_reserve", "    return Ok(None);", "parity_sub_slice_oob_indexed_indirect_bounds_match_wgpu"),
            ("                max_indices = gm_resources::gm_resources_limit", "                continue;", "parity_valid_indexed_indirect_u16_and_u32_with_offsets_and_base")]])
