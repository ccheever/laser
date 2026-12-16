from pathlib import Path
from overlay_tools import binding, replace, section, controls


def overlay(tree):
    root=tree/"metal/src"
    p=root/"resources.rs"
    section(p,"pub(super) type Map =", "pub(super) struct Resources", Path("shared/adapter/directory.rs").read_text())
    replace(p,"use std::collections::HashMap;","")
    replace(p,"self.marks.len() as u32","u32::try_from(self.marks.len()).unwrap()")
    replace(p,"self.staged.get(&key).unwrap_or_else(|| &self.live[&key])","self.object(key)")
    p.write_text(p.read_text()+binding("objects")+Path("shared/adapter/objects.rs").read_text())
    replace(p,"    pub levels: u32,", "    pub metadata: gm_owners::GmTextureData,")
    section(p,"                    let levels = if let Command::CreateMipTexture", "                    self.count.allocations(1);", """
                    let mut metadata = gm_owners::GmTextureData::default();
                    let mip = match cmd { Command::CreateMipTexture(_, _, n) => Some(*n), _ => None };
                    let levels = gm_owners::gm_texture_open(&mut metadata, u64::from(id) + 1, id,
                        mip.unwrap_or_default(), mip.is_some()).unwrap();""")
    replace(p, "                        levels,\n                    })","                        metadata,\n                    })")
    replace(p,"tex.levels", "tex.metadata.levels")
    p.write_text(p.read_text()+binding("owners"))
    p=root/"transfer.rs"
    replace(p,"base_mip.saturating_add(mip_count).min(t.levels)",
            "gm_owners::gm_texture_end(t.metadata, base_mip, mip_count).unwrap()")
    replace(p,"t.levels","t.metadata.levels",2)
    replace(p,"gm_owners::gm_texture_end","super::resources::gm_owners::gm_texture_end")
    p=root/"resources.rs"
    replace(p,"mod gm_owners {","pub(super) mod gm_owners {")
    replace(p,"{BuildHasherDefault, Hasher}","Hasher")
    def read(name):
        return Path(f"resources/oracle/adapter/{name}.rs").read_text()
    section(p,"            if !pending.is_empty() &&", "            let r = Resources", read("stage"))
    replace(p,"const PIPELINE_BATCH: usize = 8;","")
    replace(p,"type PipelineBatch = Vec<(u32, u32, Result<PreparedPipeline, String>)>;",read("pending"))
    replace(p,"mut minimums: BTreeMap", "minimums: BTreeMap")
    replace(p,"mut compute_minimums: BTreeMap", "compute_minimums: BTreeMap")
    replace(p,"let mut staged = StagedResources::default();","""let mut staged = StagedResources::default();
        let mut minimums = Slots::from_validation(minimums);
        let mut compute_minimums = Slots::from_validation(compute_minimums);""")
    replace(p,"minimums.remove(&id).unwrap_or_default()", "minimums.take_minima(id)",2)
    replace(p,"PipelineBatch::new()", "PipelineBatch::default()")
    section(p,"                    let failed = prepared.is_err();", "                        self.finish_pipelines(", read("enqueue"))
    replace(p,"vertex_layouts_digest(", "layout_digest(",2)
    replace(p,'"Metal buffer allocation failed; fix: reduce size".into()', "resource_failure(1)")
    replace(p,'"Metal texture allocation failed; fix: reduce dimensions".into()', "resource_failure(2)")
    replace(p,'"Metal sampler allocation failed".into()', "resource_failure(4)",2)
    replace(p,'format!("missing Metal variant {key:?}; fix: bake this vertex layout")',
            'diagnostic(10, &key.0.0, &key.1)')
    section(p, "                            fail(format!(", "                        })?;",
            "                            fail(diagnostic(11, &shader_key.0, &empty_layouts))")
    section(p,"                    let mut list:", "                    Object::Group(list.into_boxed_slice())", read("group"))
    section(p, "    let address = match d.address", "    device.newSamplerState",read("sampler"))
    section(p,"    let desc = ffi::pipeline_descriptor()?", "    Ok(PreparedPipeline {",read("prepare"))
    replace(p, "                    self.count.allocations(1);","",4)
    replace(p, "            let object = match cmd {", """            self.count.allocations(gm_resource_plan::gm_resources_charge(kind as u32).unwrap());
            let object = match cmd {""")
    section(p,"                    let prepared = self\n                        .shaders", "                        .ok_or_else(",
            "                    let prepared = lookup(&self.shaders, &key, false)")
    section(p, "                    let entry = self\n                        .shaders", "                        .ok_or_else(",
            "                    let entry = lookup(&self.shaders, &(shader_key, empty_layouts), true)")
    section(p,"pub(super) fn samples(",binding("objects"),read("enum")+binding("resource_plan")+binding("keys")+binding("callbacks")+binding("resource_tables")+binding("resource_registry")+read("registry")+read("key")+read("tables")+read("variant"))
    # Same slots as the shared directory. Exchange an object row before
    # touching the retained value, including rebuilds and early returns.
    replace(p, "    keys: Vec<u64>,", "    keys: Vec<u64>,\n    rows: Vec<gm_resources::GmObject>,")
    replace(p, "            keys: Vec::new(),", "            keys: Vec::new(),\n            rows: Vec::new(),")
    replace(p,"        self.handles.clear();","        self.release();\n        self.handles.clear();")
    replace(p,"self.handles[slot as usize].take().unwrap()", "self.detach(slot as usize).unwrap()")
    replace(p,"            self.keys.resize(requested as usize, 0);",
            "            self.keys.resize(requested as usize, 0);\n            self.rows.resize_with(requested as usize, Default::default);")
    replace(p,"                let at = self.edit(key, false);\n                self.handles[at] = Some(object);",
            "                self.publish(key, object);")
    replace(p,"        let at = self.edit(key, false);\n        self.handles[at].replace(object)",
            "        self.publish(key, object)")
    replace(p,"self.handles.get(self.position(pair(*key)))?.as_ref()", "self.object_at(self.position(pair(*key)), pair(*key))")
    replace(p,"self.handles.get_mut(at)?.take()", "self.detach(at)")
    replace(p,"table.handles[at].as_ref()", "table.object_at(at, pair(key))")
    p.write_text(p.read_text()+read("slots"))
    section(p,"    pub texture: u32,","pub(super) type GroupEntries", """    metadata: gm_resource_tables::GmView,
}
impl std::ops::Deref for ViewData {
    type Target = gm_resource_tables::GmView;
    fn deref(&self) -> &Self::Target { &self.metadata }
}""")
    replace(root/"transfer.rs","let ordinary = !vd.transient;", "let ordinary = vd.transient == 0;")
    section(p,"                Command::CreateTextureView(_, t)", "                Command::CreateSampler(_, d)",read("view"))
    replace(p,"pub(super) struct Pipeline {","pub(super) struct Pipeline {\n    metadata: gm_resource_registry::GmPipeline,")
    replace(p, "        id: u32,\n        prepared: PreparedPipeline,", "        metadata: gm_resource_registry::GmPipeline,\n        entry: gm_resource_registry::GmArchiveEntry,\n        prepared: PreparedPipeline,")
    section(p, "        if let Some((seal, key)) = prepared.archive_key {", "        self.objects.insert(", read("publish"))
    replace(p, "archive_key: Option<([u8; 32], archive::PipelineKey)>,", "seal: [u8; 32],")
    replace(p, "archive_key: None,", "seal: variant.manifest_sha256,")
    section(p, "                            .map(|mut prepared| {", "\n                        });", "")
    replace(p,"    pub workgroup_size: [u32; 3],","    pub(super) metadata: gm_resource_tables::GmComputeState,")
    replace(p, "Object::ComputePipeline(Box::new(prepared))", "publish_compute(id, prepared)")
    p.write_text(p.read_text()+"""
impl ComputeState {
    pub(super) fn workgroup_size(&self) -> [u32; 3] {
        [self.metadata.work_x, self.metadata.work_y, self.metadata.work_z]
    }
}
""")
    compute=root/"compute.rs"
    replace(compute,"workgroup_size: slots.workgroup_size,", "metadata: Default::default(),")
    replace(compute,"p.workgroup_size", "p.workgroup_size()",2)
    v=root/"validate.rs"
    replace(v,"type BindingSizes = BTreeMap<(u32, u32), u64>;", "type BindingSizes = Vec<resources::Minimum>;")
    replace(v,"""            if binding.min_binding_size > 0 {
                let size = minimums
                    .entry((binding.group, binding.binding))
                    .or_default();
                *size = (*size).max(binding.min_binding_size);
            }""","""            minimums.push(resources::Minimum {
                group: binding.group, binding: binding.binding, bytes: binding.min_binding_size,
            });""",2)
    replace(v,"        Ok(minimums)","        resources::minimums(minimums)",2)
    replace(v, "for (&(group, binding), &minimum) in minimums {", "for &resources::Minimum {group, binding, bytes: minimum} in minimums {",2)
    a=root/"archive.rs"
    replace(a,"descriptors: BTreeMap<Seal, BTreeMap<PipelineKey, Retained<MTLRenderPipelineDescriptor>>>,","descriptors: Vec<Entry>,")
    section(a,"#[derive(PartialEq, Eq, PartialOrd, Ord)]\npub(super) struct PipelineKey", "struct Export {", "type PipelineKey = Vec<u8>;")
    replace(a, "collection.descriptors.remove(&seal);", "collection.descriptors.retain(|entry| entry.0 != seal);")
    section(a,"        for (seal, key, descriptor) in entries {", "    fn save(", """        for entry in entries {
            resources::collect(&mut self.descriptors, entry);
        }
    }
    fn descriptor_count(&self) -> usize {
        self.descriptors.len()
    }
""")
    replace(a, "for desc in self.descriptors.values().flat_map(BTreeMap::values)", "for (_, _, desc) in &self.descriptors")
    replace(p,"(Kind::RenderPipeline as u32, id),", "(Kind::RenderPipeline as u32, metadata.desc),")
    replace(p,"                depth: prepared.depth,", "                metadata,\n                depth: prepared.depth,")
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
    replace(p,"    free: Vec<Obj<dyn MTLBuffer>>,","    cache: gm_resource_flight::GmClamp,\n    pool: [u64; 4],\n    pub(super) free: Vec<Obj<dyn MTLBuffer>>,")
    section(p,"    pub fn pipeline(", "/// Counts",read("pool")+"}\n")

    section(p,"fn count_indexed_indirect(", "fn index_bytes(", read("count"))
    section(p,"fn index_bytes(", "/// Scans",binding("resources")+binding("resource_flight")+binding("resource_effects")+read("effects"))
    replace(p,"mod gm_resource_flight {","pub(super) mod gm_resource_flight {")
    replace(p,"let draw_count = count_indexed_indirect(commands);","let mut scan = count_indexed_indirect(commands);")
    replace(root/"transfer.rs", "pub indirect_cursor: usize,", "pub indirect_batch: indirect::gm_resource_flight::GmTransferBatch,")
    p.write_text(p.read_text().split("    if draw_count == 0")[0]+read("dispatch"))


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
    try:
        p.write_text(saved+Path("shared/adapter/control.rs").read_text())
        name="gm_compare_directory"
        assert name+" ... ok" in run(cargo(tree,"--lib",name),"directory-baseline.log")
        directory=controls(tree,cargo,run,"directory",[
            ("resources.rs",anchor,early,"lib",name) for anchor,early in [
              ("        directory::gm_directory_find(","        return self.keys.len();"),
              ("        directory::gm_directory_edit(","        return 0;"),
              ("        directory::gm_directory_empty(","        return true;"),
              ("        directory::gm_directory_clear(","        return;"),
              ("            let slot = directory::gm_directory_next(","            return;"),
              ("        let requested = directory::gm_directory_capacity(","        return None;")]])
    finally:
        p.write_text(saved)
    memory=controls(tree,cargo,run,"accounting",[
        ("memory.rs",anchor,"        return MetalMemory::default();","indexed_indirect",
         "steady_indexed_indirect_frames_make_zero_allocations") for anchor in
         ["        let mut request = k::gm_account_open", "            request = k::gm_account_reply",
          "        let [device, textures, buffers, belt_idle, in_flight, retired, snapshots, zeros]"]])
    objects=controls(tree,cargo,run,"texture-state",[
        ("resources.rs","                    let levels = gm_owners::gm_texture_open", '                    return Err(fail("skip texture metadata".into()));',"parity","parity_texture_arrays_mips_and_samplers")
    ])+controls(tree,cargo,run,"objects",[
        ("resources.rs","        let at = resolved as u32", "        let resolved = u64::MAX;","surface","layer_presents_on_the_frame_command_buffer")])
    return hashes+directory+memory+objects+controls(tree,cargo,run,"pipeline",[
        ("resources.rs","        let mut op = gm_resource_registry::gm_resources_begin",
         '        return Err(Refusal{command_index:0,reason:"skip pipeline".into()});',"registration","archive_does_not_publish_a_pipeline_from_an_aborted_batch")])+controls(tree,cargo,run,"resources",[
        ("indirect.rs",anchor,early,"indexed_indirect",test) for anchor,early,test in [
            ("        let mut slot = gm_resource_flight::gm_flight_acquire", '        return Err("skip acquire".into());', "steady_indexed_indirect_frames_make_zero_allocations"),
            ("    let mut status = gm_resource_flight::gm_flight_open", "    return Ok(None);", "parity_sub_slice_oob_indexed_indirect_bounds_match_wgpu"),
            ("                reply.count = gm_resources::gm_indirect_step", "        return Err(String::new());", "parity_valid_indexed_indirect_u16_and_u32_with_offsets_and_base")]])
