from importlib.util import module_from_spec,spec_from_file_location
from pathlib import Path

projections=("broad","bodies","geometry","mesh","convex")
faults={"closest_normal":"None","source_normal":"None","source_patch":'Err(StepError::Invalid("triangle area"))',"local_xz":"[[0.;2];2]"}

faults.update(extras="()",rediscovered="Some(false)",feature="0",source_contact="Patch::default()",record="()",ordered_parts="Vec::new()",in_window="false",all_parts=None,cold=None,ordinary_active=None,ordinary_cold=None,ordinary_next=None,ordinary_discovery=None)

def install(src,skip=False):
    spec=spec_from_file_location("bp_provider","broad/oracle/project.py")
    provider=module_from_spec(spec)
    spec.loader.exec_module(provider)
    provider.install(src)
    def body(name):
        data=(Path(__file__).parent/"adapter"/(name+".rs")).read_text()
        if skip:
            for label,reply in faults.items():
                if reply is None: continue
                marker="fn "+label+"("
                if marker not in data:continue
                at=data.index("{",data.index(marker))+1
                data=data[:at]+'if std::env::var("P3_FAULT").as_deref()==Ok("'+label+'"){return '+reply+';}'+data[at:]
            if name=="walk":
                for label,marker,reply in [
                    ("all_parts","    let mut cursor=",'    let active=active && std::env::var("P3_FAULT").as_deref()!=Ok("all_parts");'),
                    ("ordinary_active","        all_parts(a,b,plan.full_product)",'        let mut plan=plan;if std::env::var("P3_FAULT").as_deref()==Ok("ordinary_active"){plan.full_product=false;}'),
                    ("ordinary_cold","        walk_result(group_bridge::p3_walk_cold",'        if std::env::var("P3_FAULT").as_deref()==Ok("ordinary_cold"){return None;}'),
                    ("ordinary_discovery","        match group_bridge::p3_walk_rediscovered",'        if std::env::var("P3_FAULT").as_deref()==Ok("ordinary_discovery"){return Some(false);}'),
                    ("ordinary_next","    item.present.then_some",'    if std::env::var("P3_FAULT").as_deref()==Ok("ordinary_next"){return None;}')]:
                    assert data.count(marker)==1,label
                    data=data.replace(marker,reply+"\n"+marker)
        return data
    d=src/"geometry"
    p=d/"source_mesh.rs"
    s=p.read_text()
    p.write_text(body("source")+s[s.index("#[cfg(test)]"):])
    p=d/"mesh_window.rs"
    s=p.read_text()
    p.write_text(body("window")+s[s.index("impl Shapes3D {"):])

    p=src/"part_walk.rs"
    s=p.read_text()
    p.write_text(s[:s.index("impl Walk for ()")]+body("walk"))
    p=src/"mesh_windows.rs"
    s=p.read_text()
    s=s.replace("if self.digest != Some(d.shape_digest) {","if group_bridge::p3_walk_plan(true,self.digest!=Some(d.shape_digest),self.indexed,false,0).unwrap().load_grids {")
    s=s.replace("super::step::all_parts(a, b, active && !indexed)", "super::step::all_parts(a,b,group_bridge::p3_walk_plan(true,false,self.indexed,active,indexed as u32).unwrap().full_product)")
    a=s.index("    fn record(")
    s=s[:a]+body("paths")+s[s.index("impl<I: Index> Fields<I> {",a):]
    s=s.replace("    paths: Vec<(u32, Aabb)>,","    paths: Vec<u32>,").replace("    extra: Vec<ManifoldKey>,","    extra: Vec<u64>,")
    a=s.index("        let start = self.extra.partition_point")
    s=s[:a]+"        extras(&self.extra,p,&mut self.selected);\n"+s[s.index("        sort_unique(&mut self.selected);",a):]
    # Project the test-only observation rows back to Rust values.
    s=s.replace("f.extra.push(extra);","f.extra.extend(encode_key(extra));").replace("    f.paths\n}","    f.paths.chunks_exact(7).map(decode_path).collect()\n}")
    for seed in ("smaller","key(2)","larger"):
        s=s.replace("f.extra.push("+seed+");","f.extra.extend(encode_key("+seed+"));")
    s=s.replace("    cold_pair: Option<Pair>,","    cold_ids: Vec<u32>,\n    cold_low: bool,\n    cold_pair: Option<Pair>,")
    s=s.replace("sort_unique(&mut self.cold_parts);","self.cold_ids=ordered_parts(&mut self.cold_parts,low);self.cold_low=low;")
    s=s.replace("sort_unique(&mut self.selected);","ordered_parts(&mut self.selected,low);")
    s=s.replace("let i = self.cold_parts.partition_point(|&part| part < at);","""let cursor=group_bridge::P3PartPair{i:at.0.try_into().unwrap(),j:at.1.try_into().unwrap()};
        let i=group_bridge::p3_window_cold(&self.cold_ids,self.cold_low,cursor).unwrap() as usize;""")
    s=s.replace("id < placed.len() && placed.cluster_intersects(id, bound, slop)","in_window(placed,id,bound,slop)")
    if skip:
        s=s.replace("let cursor=group_bridge", 'if std::env::var("P3_FAULT").as_deref()==Ok("cold"){return None;}let cursor=group_bridge')
    p.write_text(s+"\n"+body("selection"))

    p=d/"mod.rs"
    s=p.read_text()
    p.write_text(s[:s.index("pub(crate) fn source_contact(")]+body("contact")+s[s.index("pub(crate) fn sweep_patch("):])
    p=src/"source_geometry.rs"
    s=p.read_text().replace("pub(super) type Names = Vec<[PartFeature; 7]>;",body("names"))
    p.write_text(s[:s.index("pub(super) fn feature(")]+body("feature")+s[s.index("pub(super) fn empty("):])

suites=[
    ("source","3d",["--lib","--","--include-ignored","--test-threads=1","source_mesh::tests::","mesh_cost::"]),
    ("terrain","3d",["--test","heightfield","--test","source_ground","--test","mesh_sweeps","--","--include-ignored","--test-threads=1"]),
    ("hulls","hulls",["--","--test-threads=1"])]
