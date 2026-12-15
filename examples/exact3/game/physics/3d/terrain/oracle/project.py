from importlib.util import module_from_spec,spec_from_file_location
from pathlib import Path

projections=("broad","bodies","geometry","mesh","convex")
faults={"closest_normal":"None","source_normal":"None","source_patch":'Err(StepError::Invalid("triangle area"))',"local_xz":"[[0.;2];2]"}

faults.update(record="()",ordered_parts="Vec::new()",in_window="false",all_parts=None,cold=None)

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
            if name=="walk":data=data.replace("let rows=", 'let active=active && std::env::var("P3_FAULT").as_deref()!=Ok("all_parts");let rows=')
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
    p.write_text(s[:s.index("pub(crate) fn all_parts(")]+body("walk"))
    p=src/"mesh_windows.rs"
    s=p.read_text()
    a=s.index("    fn record(")
    s=s[:a]+body("paths")+s[s.index("    fn rediscovered(",a):]
    s=s.replace("    cold_pair: Option<Pair>,","    cold_ids: Vec<u32>,\n    cold_low: bool,\n    cold_pair: Option<Pair>,")
    s=s.replace("sort_unique(&mut self.cold_parts);","self.cold_ids=ordered_parts(&mut self.cold_parts,low);self.cold_low=low;")
    s=s.replace("sort_unique(&mut self.selected);","ordered_parts(&mut self.selected,low);")
    s=s.replace("let i = self.cold_parts.partition_point(|&part| part < at);","""let cursor=group_bridge::P3PartPair{i:at.0.try_into().unwrap(),j:at.1.try_into().unwrap()};
        let i=group_bridge::p3_window_cold(&self.cold_ids,self.cold_low,cursor).unwrap() as usize;""")
    s=s.replace("id < placed.len() && placed.cluster_intersects(id, bound, slop)","in_window(placed,id,bound,slop)")
    if skip:
        s=s.replace("let cursor=group_bridge", 'if std::env::var("P3_FAULT").as_deref()==Ok("cold"){return None;}let cursor=group_bridge')
    p.write_text(s+"\n"+body("selection"))

suites=[
    ("source","3d",["--lib","--","--include-ignored","--test-threads=1","source_mesh::tests::","mesh_cost::"]),
    ("terrain","3d",["--test","heightfield","--test","source_ground","--test","mesh_sweeps","--","--include-ignored","--test-threads=1"]),
    ("hulls","hulls",["--","--test-threads=1"])]
