from pathlib import Path
from overlay_tools import section, binding, replace, controls


def overlay(tree):
    for name in ["compute","render"]:
        p=tree/("metal/src/"+name+".rs")
        render=name=="render"
        p.write_text(p.read_text()+binding("passes")+Path("passes/oracle/adapter/cache.rs").read_text())
        if render:
            section(p,"    let mut pipeline_dirty", "    let mut groups:",
                    "    let mut pipeline = None;\n    let mut cache=Cache::new();")
            section(p,"                let changed = vertices", "                    vertices[slot] = Some(next);",
                    """                let same=vertices[slot].is_some_and(|(old,_,_)|std::ptr::eq(old,buf));
                if cache.visit(3,slot as u32,0,same,next.1 as u64,next.2) {""")
            replace(p,"                    dirty_vertices |= 1u16 << slot;","")
            replace(p,"!pipeline_dirty && (dirty_vertices & (1u16 << i)) == 0", "!cache.mask(6,i as u32)")
        else:
            section(p,"    let total = u64::from(wx)", "        return Err(format!(",
                    """    let mut threads=[0];
    let pipeline_max=state.maxTotalThreadsPerThreadgroup() as u64;
    if !gm_passes::gm_passes_threads(wx,wy,wz,pipeline_max,&mut threads).unwrap() {
        let total=threads[0];""")
            section(p,"    let mut pipeline_dirty", "    let mut groups:", "    let mut cache=Cache::new();")
        section(p, "                if pipeline.is_some_and", "                    continue;",
                "                if !cache.visit(0,0,h.index,false,0,0) {")
        replace(p,"                pipeline_dirty = true;", "")
        replace(p,"if last_group.replace((*i, h.index)) == Some((*i, h.index)) {",
                "if !cache.visit(1,*i,h.index,false,0,0) {")
        section(p,"                let changed =", "                    groups[slot] = Some(group);",
                """                let same=groups[slot].is_some_and(|old|std::ptr::eq(old.as_ptr(),group.as_ptr()));
                if cache.visit(2,slot as u32,0,same,0,0) {""")
        replace(p,"                    dirty_groups |= 1u8 << slot;","")
        replace(p,"if pipeline_dirty || dirty_groups != 0"+(" || dirty_vertices != 0" if render else "")+" {",
                "if cache.mask(4,0) {")
        replace(p,"!pipeline_dirty && (dirty_groups & (1u8 << b.group)) == 0","!cache.mask(5,b.group as u32)")
        section(p,"                    pipeline_dirty = false;", "                }\n",
                "                    cache.mask(7,0);")
        install_sizes(p, render)


def install_sizes(p, render):
    if render:
        section(p, "    let mut stage_lengths =", "    let mut index_buffer",
                "    let mut stage_lengths = [Sizes::default(); 2];")
        replace(p, "stage_sizes_valid = [false; 2];",
                "for stage in &mut stage_lengths { stage.pipeline(); }")
        replace(p, "                        let mut sizes_changed = !stage_sizes_valid[si];\n", "")
        section(p, "                            if lengths[*slot as usize] != size {",
                "                            ffi::bind_buffer(",
                "                            lengths.bind(*slot, size);")
        replace(p, "                            stage_sizes_valid[si] = true;\n", "")
    else:
        section(p, "    let mut lengths =", "    for c in commands {",
                "    let mut lengths = Sizes::default();")
        replace(p, "sizes_valid = false;", "lengths.pipeline();")
        replace(p, "                    let mut sizes_changed = !sizes_valid;\n", "")
        replace(p, "                        sizes_valid = true;\n", "")
    indent = " " * (28 if render else 24)
    call = "ffi::bind(" if render else "ffi::compute_bind("
    section(p, indent+"if let Bound::Buffer(_, _, size) = bound", indent+call,
            indent+"if let Bound::Buffer(_, _, size) = bound {\n"+
            indent+"    lengths.bind(slot, *size);\n"+indent+"}")
    replace(p, "&& sizes_changed", "&& lengths.upload()")
    replace(p, "s.pack_sizes_buffer(|s| lengths[s as usize])",
            "s.pack_sizes_buffer(|s| lengths.length(s))")
    with p.open("a") as target:
        target.write(Path("passes/oracle/adapter/sizes.rs").read_text())


def bypass(tree,cargo,run):
    compute="metal_vs_wgpu_integer_compute_indirect_dispatch_and_read_buffer_parity"
    return size_controls(tree, cargo, run) + controls(tree,cargo,run,"passes",[
        ("render.rs","        gm_passes::gm_passes_event", "        return true;", "parity","repeated_native_binds_cost_one_pass_state_change"),
        ("compute.rs","        gm_passes::gm_passes_event","        return false;","compute_parity",compute),
        ("compute.rs","    let mut threads=[0];",'    return Err("skip workgroup".into());',"compute_parity",compute)])


def size_controls(tree, cargo, run):
    bind = "        gm_passes::gm_passes_sizes(&mut self.0, 1, slot.into(), size)"
    return controls(tree, cargo, run, "pass_sizes", [
        ("compute.rs", bind, "        self.0[slot as usize] = 4; return;", "compute_parity",
         "metal_vs_wgpu_integer_compute_indirect_dispatch_and_read_buffer_parity"),
        ("render.rs", bind, "        self.0[slot as usize] = 4; return;", "parity",
         "parity_packed_buffer_uploads_and_steady_belt"),
    ])
