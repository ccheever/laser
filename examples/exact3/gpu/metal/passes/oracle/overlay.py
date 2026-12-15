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


def bypass(tree,cargo,run):
    compute="metal_vs_wgpu_integer_compute_indirect_dispatch_and_read_buffer_parity"
    return controls(tree,cargo,run,"passes",[
        ("render.rs","        gm_passes::gm_passes_event", "        return true;", "parity","repeated_native_binds_cost_one_pass_state_change"),
        ("compute.rs","        gm_passes::gm_passes_event","        return false;","compute_parity",compute),
        ("compute.rs","    let mut threads=[0];",'    return Err("skip workgroup".into());',"compute_parity",compute)])
