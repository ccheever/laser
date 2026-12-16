from pathlib import Path
from overlay_tools import binding, replace, section, controls


def overlay(tree):
    p=tree/"metal/src/validate.rs"
    section(p, "        let entry = |name: &str, stage|", "        let vertex = entry(",
            Path("validation/oracle/adapter/stage.rs").read_text())
    for anchor,end in [("entries.iter().any(|entry| entry.binding", ',\n                    "shader binding too small'),
                       ("entries.iter().any(|entry| {", ',\n                    "compute shader binding too small')]:
        section(p,anchor,end,"sufficient(entries,binding,minimum)")
    section(p,"fn is_transient(", "pub(super) fn texture_descriptor(", binding("validation")+binding("preflight")+Path("validation/oracle/adapter/minimum.rs").read_text())
    section(p,"        !is_transient(d)\n            || (d.usage", '        "transient texture descriptor',
            "        gm_validation::gm_validation_texture(d.usage.0, 0, levels, d.layers, false, false).unwrap(),")
    for kind in ("Color","Depth"):
        section(p,f"                        !is_transient(d)\n                            || (matches!(a.load, {kind}Load",'                        "transient '+kind.lower(),
                f"                        gm_validation::gm_validation_texture(d.usage.0, 1, 0, 0, matches!(a.load, {kind}Load::Clear(_)), a.store==Store::Discard).unwrap(),")
    for what in ("view.attachment(&resolve)?","view.texture(texture)?"):
        replace(p,f"!is_transient({what})",f"gm_validation::gm_validation_texture({what}.usage.0, 2, 0, 0, false, false).unwrap()")
    section(p,"                        r.x.checked_add(", '                        "scissor exceeds',
            "                        gm_validation::gm_validation_clip(r.x,r.y,r.width,r.height,size.width,size.height).unwrap(),")
    section(p,"        let total = u64::from(wx)",'            "Metal compute workgroup_size',
            """        let [a,b,c]=self.max_threads;
        require(
            gm_validation::gm_validation_threads(wx,wy,wz,a,b,c,self.max_total_threads).unwrap(),""")
    section(p,"    fn draw_bounds(","#[cfg(all(test, any(target_os",
            Path("validation/oracle/adapter/draw.rs").read_text())

    with p.open("a") as target:
        target.write(binding("keys")+binding("visitors"))
        target.write(Path("validation/oracle/adapter/variant.rs").read_text())

    lib = p.with_name("lib.rs")
    section(lib, "        self.shaders\n            .range((key,", "    pub fn register_shaders(",
            """        validate::selected_variant(&self.shaders, key, None)
            .map(|(variant, _)| &variant.reflection)
    }""")
    section(lib, "            match layouts {", "        .with_compute_limits(",
            """            validate::selected_variant(&self.shaders, key, layouts)
                .map(|(variant, _)| variant)
        })""")


def variant_controls(tree, cargo, run):
    name = "seeded_conflicting_reflections_refuse_the_whole_registration_batch"
    lookup = "        let selected = gm_visitors::gm_variant_find("
    return controls(tree, cargo, run, "variant", [
        ("lib.rs", "        validate::selected_variant(&self.shaders, key, None)",
         "        return None;", "registration", name),
        ("lib.rs", "            validate::selected_variant(&self.shaders, key, layouts)",
         "            if layouts.is_none() { return None; }", "registration", name),
        ("validate.rs", lookup, "        if layouts.is_some() { return None; }",
         "registration", "seeded_baked_layout_mismatch_is_refused_then_repair_commits"),
    ])


def bypass(tree,cargo,run):
    return variant_controls(tree,cargo,run)+controls(tree,cargo,run,"validation",[
        ("validate.rs", "            let held = variant.stage(name.as_bytes(), stage);", '            return Err("skipped entry".to_string());', "lib", "seeded_baked_shader_registration_and_pipeline_reflection"),
        ("validate.rs", "    entries.iter().any(|entry| {", "    return true;", "lib", "changed_draw_state_refuses_before_publication"),
        ("validate.rs", "        let (fmt, size) = self.indexed", "        return Ok(());", "lib", "seeded_direct_draw_ranges_exceed_bound_slices"),
        ("validate.rs", "        let [a,b,c]=self.max_threads;", "        return Ok(BindingSizes::new());", "compute_parity", "seeded_metal_compute_preflight_refusals_and_zero_partial_mutation"),
        ("validate.rs", "    require(\n        gm_validation::gm_validation_texture", "    return Ok(());", "lib", "seeded_transient_texture_descriptor_and_pass_uses"),
        ("validate.rs", "                    require(\n                        gm_validation::gm_validation_clip", '                    return Err("skip scissor".into());', "parity", "parity_blending_viewports_scissors_culling")])
