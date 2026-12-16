"""Use the shared mesh projection and the accepted-row K operations in Cargo."""
import hashlib,os,re,subprocess,sys
from pathlib import Path
sys.path.insert(0,"oracle")
from check import build,root,evidence
from seam_build import module
import project

mesh=module("mesh_overlay","mesh/oracle/overlay.py")
cut,replace=mesh.cut,mesh.replace
adapter=Path("geometry/oracle/adapter")
def read(folder,file):
    return (folder/(file+".rs")).read_text()

def mesh_view(d):
    p=d/"mesh.rs"
    old=p.read_text()
    header=old[:old.index("const END")]
    tests=old[old.index('#[cfg(test)]\n#[path = "../../tests/unit/mesh_seals.rs"]'):]
    tests=cut(tests,"impl TriMesh3D",'#[path = "source_mesh.rs"]',"")
    bridge=read(mesh.here,"seal").replace("mesh_bridge","group_bridge")
    bridge=cut(bridge,"    fn project(store:","// The Rust trait","}\n")
    view=read(mesh.here,"view").replace("    fn project(store:", "    pub(super) fn project(store:")
    p.write_text("\n".join([header,bridge,view,read(mesh.here,"access"),read(mesh.here,"admission"),
                         read(adapter,"triangles"),tests]))
    p=d/"source_mesh.rs"
    transient=cut(read(mesh.terrain,"source"),"        let mut mesh=",
                  "    pub(super) fn source_normal","        Ok(Self::transient(store))\n    }\n")
    old=p.read_text()
    p.write_text(transient+old[old.index("#[cfg(test)]"):])
    p=d/"mesh_window.rs"
    old=p.read_text()
    p.write_text(read(mesh.terrain,"window")+old[old.index("impl Shapes3D {"):])
    p=d/"probe.rs"
    if p.exists():
        # Use the public typed topology accessor in the stock observer.
        p.write_text(p.read_text().replace("m.vertices","m.topology().0").replace("m.triangles","m.topology().1")
                     .replace("&m.topology().0","m.topology().0"))

def apply(src,controls=False):
    d=src/"geometry"
    mesh_view(d)
    mod=d/"mod.rs"
    s=mod.read_text()
    s=cut(s,"pub(crate) fn source_contact(","pub(crate) fn sweep_patch(",read(mesh.terrain,"contact"))
    s+=read(Path("geometry/oracle/seams"),"loans")
    s=cut(s,"        let Quat{x,y,z,w}=b.rot;","    }\n    pub fn placed", """
        publish(out,kg::p3_geo_accepted_place(&k_frame(self),k_store(self),&geo_body(b)).unwrap());
""")
    s=replace(s,"kg::p3_geo_len(","kg::p3_geo_accepted_len(")
    s=replace(s,"kg::p3_capsule_travel(&k_frame(self.0),kv(body.p),kv(body.v),kv(body.spin),dt)",
              "kg::p3_geo_accepted_travel(&k_frame(self.0),&geo_body(body),dt)")
    s=replace(s,"kg::p3_local_plane(&k_pose(body.pose),","kg::p3_geo_accepted_plane(&geo_child(self),&geo_body(body),")
    s=cut(s,"        let a=self.local_plane(body,origin,n);","    }\n}", """
        kg::p3_geo_accepted_support(&geo_child(self),&geo_body(body),&k_pose(self.inputs.relative),
            kv(self.collider.unwrap().offset),kv(origin),&wp(n),&k_frame(&self.parts),k_store(&self.parts),part.try_into().unwrap()).unwrap()
""")
    s=s.replace("poly::patch(result.patch)","mesh_snapshot(result.patch,a,b)")
    s+="\n"+read(mesh.here,"snapshot")
    s=replace(s,"kg::p3_patch_capture(&rounded::incoming_ref(self),0,1,0,0)","kg::p3_mesh_snapshot(&rounded::incoming_ref(self),0,0)")
    s=replace(s,"    k_ranks: Vec<f32>,","")
    s=replace(s,"s.k_ranks.clear();","let mut winner=kg::p3_region_begin().unwrap();")
    s=replace(s,"for row in s.k_axes.chunks_exact(4).take(scan.count as usize){",
              "for (index,row) in s.k_axes.chunks_exact(4).take(scan.count as usize).enumerate(){")
    s=replace(s,"s.k_ranks.extend([gap,time]);","kg::p3_region_offer(&mut winner,index as u32,gap,true,time).unwrap();")
    s=cut(s,"        // A short clip loan","        if best.count==0", """
        let best=loop{
            let b=kg::p3_geo_ranked(&frame,store,&shape,points,&scan,&request,&s.k_axes,winner,&mut s.k_hits).unwrap();
            assert_ne!(b.count,u32::MAX);
            let size=8*b.count as usize;
            if size<=s.k_hits.len(){break b;}
            s.k_hits.resize(size,0);
        };
""")
    for field in ("k_poly","k_buffer"):
        if "s."+field not in s and not any(("s."+field) in p.read_text() for p in d.glob("*.rs")):
            s=s.replace("    "+field+": Vec<u32>,","")
    if controls: s=instrument(s)
    mod.write_text(s)
    search=src/"ccd/search.rs"
    s=search.read_text()
    s=cut(s,"        let mut axis = p.n;","        // `share`","""
        let mut region_bound=group_bridge::p3_mesh_bound(
            group_bridge::GMV3{x:p.n.x,y:p.n.y,z:p.n.z},contact && advances<budget
        ).unwrap();
""")
    s=replace(s,"                            bound = Some(None);","                            region_bound.state = 1;")
    s=cut(s,"                let dt = match grant(","            };\n        let travel", """
                let dt=grant(n,sigma,eps,share,region);
                group_bridge::p3_region_visit(&mut region_bound,dt.is_some(),
                    dt.unwrap_or_default(),n.x,n.y,n.z).unwrap();
""")
    s=replace(s,"        if bound.is_none() {","""
        let axis=V::new(region_bound.x,region_bound.y,region_bound.z);
        let bound=match region_bound.state {
            0=>None,1=>Some(None),2=>Some(Some(region_bound.time)),_=>unreachable!()
        };
        if bound.is_none() {""")
    search.write_text(s)

def install(src,skip):
    project.install(src)
    apply(src,True)

def instrument(s):
    names=set(re.findall(r"kg::(p3_geo_accepted_\w+|p3_geo_ranked|p3_mesh_snapshot|p3_region_offer)\(",s))
    assert len(names)==8,names
    global routes
    routes=sorted(names)
    # Override the actual result after K returns. An answer recovered
    # from Rust instead of the K return would leave the output unchanged.
    for name in routes:
        key="kg::"+name+"("
        start=0
        while (begin:=s.find(key,start))>=0:
            end=begin+len(key)
            depth=1
            while depth:
                depth+=(s[end]=="(")-(s[end]==")")
                end+=1
            assert s[end:end+9]==".unwrap()"
            end+=9
            test='std::env::var("P3_ROW").as_deref()==Ok("'+name+'")'
            if name=="p3_region_offer":
                change=s[begin:end]+'; if '+test+' {winner=kg::p3_region_begin().unwrap();}'
            else:
                change='({let value='+s[begin:end]+'; if '+test+'{Default::default()}else{value}})'
            s=s[:begin]+change+s[end:]
            start=begin+len(change)
    return s

def audit():
    sys.argv=["oracle/group.py","geometry"]
    import group
    expected=group.vectors.read_text()
    actual=group.sample(sys.modules[__name__])
    if actual!=expected:
        (build/"seam-output.txt").write_text(actual)
        raise AssertionError(next((i for i,(a,b) in enumerate(zip(actual.splitlines(),expected.splitlines())) if a!=b),"length"))
    results={}
    for name in routes:
        proc=subprocess.run(["./record"],cwd=build,env=dict(os.environ,P3_ROW=name),capture_output=True,timeout=120)
        changed=proc.stdout!=expected.encode() or proc.returncode!=0
        print("accepted row",name,proc.returncode,changed,flush=True)
        assert changed,name
        results[name]=dict(exit=proc.returncode,output=hashlib.sha256(proc.stdout).hexdigest())
    evidence["accepted_routes"]=dict(rows=len(actual.splitlines()),faults=results)

if __name__=="__main__": audit()
