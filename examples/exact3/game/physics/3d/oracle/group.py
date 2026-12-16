"""Reproducible checks for the lead's groups with private Rust observers."""
from pathlib import Path
import hashlib,json,os,shutil,sys,subprocess
from laser_tests import complete
from check import build,root,crate,run,rust,laser,evidence,wasm_linker
from join import library

group=Path(sys.argv[1])
harness=group/"oracle"
vectors=harness/"vectors.txt"
name=group.name
entry="p3_probe_"+name

def sample(adapter=None,skip=False):
    scratch=build/"observer"
    if scratch.exists(): shutil.rmtree(scratch)
    src=scratch/"3d/src"
    shutil.copytree(crate/"src",src)
    for dep in ("core","sources","hulls"):
        (scratch/dep).symlink_to(crate.parent/dep,target_is_directory=True)
    target=src/(harness/"module").read_text().strip()
    observer=(harness/"cases.rs").read_text()
    if name=="solver":
        original=target.read_text()
        a=original.index("        let b = &mut self.bodies;",original.index("    pub fn solve("))
        source=original[a:original.index("        let counted = self.order_rows",a)]
        observer=observer.replace("// ISLANDS","compute_islands(&mut state);" if adapter else source.replace("self.","state."))
    if name in ("drift","commit","step"):
        sys.path.insert(0,str(harness.resolve()))
        from observe import observe
        observer=observe(crate,adapter)
    if (harness/"fixtures.py").exists():
        sys.path.insert(0,str(harness.resolve()))
        from fixtures import fixtures
        observer+="\n"+fixtures(crate)
    if name=="search":
        original=(src/"ccd/search.rs").read_text()
        left=original.index("        let reserve = |")
        right=original.index("        #[cfg(test)]\n        let mut visits",left)
        grant=adapter.grant_code(skip) if adapter else original[left:right]
        observer+="\n"+(harness/"axis.rs").read_text().replace("// GRANT",grant)
    if name=="broad":
        observer+="\n"+(harness/("projected.rs" if adapter else "stock.rs")).read_text()
        if not adapter:
            raw=(src/"broadphase.rs").read_text()
            begin=raw.index("        if !rebuild {",raw.index("        joints.apply(&mut self.known"))
            part=raw[begin:raw.index("        self.target_only = targets;",begin)]
            observer=observer.replace("// ORIGINAL CLASSIFICATION",part.replace("self.","state.").replace("marks.revision()","revision"))
            start=raw.index("        let centre = vec3(body.mass.local_centre);")
            shape=raw[start:raw.index("        let mut proxy = Self",start)]
            observer=observer.replace("// ORIGINAL PROXY SHAPE",shape.replace("root != e","child").replace("parts.placed(&body)","parts.placed(body)"))
            start=raw.index("        if let Some(target) = body")
            observer=observer.replace("// ORIGINAL ENDPOINT",raw[start:raw.index("        Ok(proxy)",start)])
            a=raw.index("        let rows: Vec<&Joint3D> = match &joints")
            b=raw.index("        let mut list = std::mem::take(&mut self.joints);",a)
            checks=raw[a:b].replace("match &joints","match read").replace("l.max_entity_slots","limit")
            observer=observer.replace("// ORIGINAL JOINT CHECKS",checks)
            # Compare the marked joint path on its original World reads.
            left=raw.index("    fn same_joint(")
            right=raw.index("    /// The indices a refresh",left)
            compare=raw[left:right].replace("    fn same_joint(", "    pub(super) fn same_joint(")
            start=raw.index("            for i in 0..old.len() {",right)
            end=raw.index("        }\n        sort_unique(old);",start)
            body=compare+"""
    pub(super) fn changed_joints(&self,w:&World,marks:&engine::Marks<'_>,ids:impl Iterator<Item=u32>,out:&mut Vec<u32>){
        out.extend(ids.filter(|&id| !self.same_joint(w,marks,id)));
    }
    pub(super) fn joint_owed(&self,w:&World,marks:&engine::Marks<'_>,old:&mut Vec<u32>){
"""+raw[start:end]+"    }\n"
            walk=raw[raw.index("            while let Some(id) = walk.pop()"):raw.index("        // A joint whose row is edited")]
            body+="""
    pub(super) fn collect_dirty(w:&World,marks:&engine::Marks<'_>,links:&[u32],poses:&[u32],old:&mut Vec<u32>){
        let mut walk=links.to_vec();
        walk.extend_from_slice(poses);
"""+walk
            # Exercise the original retire/install blocks separately.
            drop=raw.index("                if p.id == p.body.id {",raw.index("            let mut prior_collider = None;"))
            retire=raw[drop:raw.index("            }\n            let e = marks",drop)]
            start=raw.index("            if p.body.endpoint_moves {",drop)
            install=raw[start:raw.index("            if i >= self.slots.len()",start)]
            body+="""
    pub(super) fn retire_proxy(&mut self,p:&Proxy,id:u32){
        let prior_collider;
"""+retire+"""
    }
    pub(super) fn install_proxy(&mut self,w:&World,p:&mut Proxy,prior_collider:Option<EntityKey>,
        repair:bool,rebuild:bool,slop:f32){
        let e=p.id.to_entity();
        let id=e.index;
        let root=p.body.id.to_entity();
"""+install.replace("c.slop","slop")+"    }\n"
            start=raw.index("        let shape_digest = engine::resource_digest::<Shapes3D>")
            end=raw.index("        self.target_only.retain",start)
            body+="""
    pub(super) fn repair_set(&mut self,w:&World,key:&EngineKey,old:&mut Vec<u32>,repair:bool)->bool{
        let c=*w.resource::<PhysicsConfig>();
        let marks=engine::marks(w,key);
        let rebuild=self.since.is_none();
"""+raw[start:end]+"""
        refresh_shapes
    }
    pub(super) fn sort_holds(&mut self){sort_unique(&mut self.holds);}
"""
            a=raw.index("        // Wake the whole support")
            b=raw.index("        sort_unique(&mut self.holds);",a)
            c=raw.index("        if !repair && !rebuild && !self.holds.is_empty()",b)
            end=raw.index("        if self.slots.len() > l.max_entity_slots",c)
            body+="""
    pub(super) fn wake_support(&mut self){
"""+raw[a:b]+"""
    }
    pub(super) fn retain_support(&self,old:&mut Vec<u32>,repair:bool,rebuild:bool){
"""+raw[c:end]+"""
    }
"""
            # Expose comparison on an already materialized loan for the observer.
            body+="""
    pub(super) fn input_value<T:BroadInput>(p:&Proxy,now:Option<T>)->bool{
        T::same(p,now)
    }
"""
            # Select the same source blocks used for rebuilds and queries.
            a=raw.index("                old.clone_from(&self.retry);",raw.index("    pub fn refresh("))
            b=raw.index("                (JointRead::all(w), self.expand",a)
            c=raw.index("        match self.since.filter(|_| current)")
            end=raw.index("        let mut read = Vec::new();",c)
            live=raw.index("marks\n                .entity(id)",end)
            done=raw.index("\n            else",live)
            body+="""
    pub(super) fn select_rows(&self,w:&World,key:&EngineKey,current:bool,rebuild:bool,ids:&mut Vec<u32>)->Result<(),StepError>{
        if rebuild{
            let old=ids;
"""+raw[a:b]+"""
            return self.expand(w,key,old);
        }
        let mut old=Vec::new();
"""+raw[c:end]+"""
        *ids=old;
        Ok(())
    }
    pub(super) fn live_proxy(w:&World,marks:&engine::Marks<'_>,id:u32)->Option<Entity>{
        """+raw[live:done]+"""
    }
"""
            raw=raw[:left]+body+raw[right:]+"\n"+(harness/"adapter/indexed.rs").read_text()
            raw+="\n"+(harness/"adapter/saved.rs").read_text().split("// PROJECTION")[0]
            raw=raw.replace("    fn unchanged<T:", "    pub(super) fn unchanged<T:")
            (src/"broadphase.rs").write_text(raw.replace("    fn unchanged_ancestor(", "    pub(super) fn unchanged_ancestor("))
    readers=harness/"inputs.tsv"
    if readers.exists():
        for row in readers.read_text().splitlines():
            path,fun=row.split("\t")
            source=(crate/path).read_text()
            i=source.index(fun if fun.startswith("struct ") else "fn "+fun+"(")
            observer+="\n"+source[i:source.index("\n}",i)+2]+"\n"
    target.parent.joinpath("probe.rs").write_text(observer)
    with target.open("a") as f:
        f.write('\n#[path="probe.rs"] mod probe;\npub(crate) fn observe_for_k() {probe::run()}\n')
    before=crate/"src"/target.relative_to(src)
    assert target.read_bytes().startswith(before.read_bytes())
    module=(harness/"module").read_text().split("/")[0].split(".")[0]
    with (src/"lib.rs").open("a") as f:
        f.write('\npub fn run_observer() { '+module+'::observe_for_k() }\n')
    if name=="search":
        with (src/"ccd.rs").open("a") as f:
            f.write("\npub(crate) fn observe_for_k() {trajectory::observe_for_k()}\n")
        search=src/"ccd/search.rs"
        search.write_text(search.read_text().replace("fn plane_time(","pub(super) fn plane_time("))
    if name=="terrain":
        with (src/"mesh_windows.rs").open("a") as f:
            f.write("\n"+(harness/"windows_probe.rs").read_text())
        for module,child in (("mod","mesh"),("mesh","source_mesh")):
            with (src/"geometry"/(module+".rs")).open("a") as f:
                f.write("\npub(crate) fn observe_for_k() {"+child+"::observe_for_k()}\n")
    if name=="broad":
        phase=src/"broadphase.rs"
        source=phase.read_text()
        for method in ("endpoint_bound","predict"):
            source=source.replace("    fn "+method+"(", "    pub(super) fn "+method+"(")
        phase.write_text(source)
    if name=="broad" and not adapter:
        # Enable only the tree's own test counters, stale seed and pair
        # budget. The Cargo suites compile the original cfg(test) paths.
        original=target.read_text()
        left,right=original.split("    /// The entries the listing",1)
        middle,right=right.split("    fn list(",1)
        right,tests=right.split('#[path = "../tests/unit/overlaps.rs"]',1)
        target.write_text(left.replace("#[cfg(test)]","")+"    /// The entries the listing"+middle+
            "    fn list("+right.rstrip().removesuffix("#[cfg(test)]").replace("#[cfg(test)]","")+
            '#[cfg(test)]\n#[path = "../tests/unit/overlaps.rs"]'+tests)
    if name=="bodies":
        authored=src/"authored.rs"
        authored.write_text(authored.read_text().replace("fn invert(","pub(super) fn invert("))
    if name=="geometry":
        queries=src/"geometry/query_shapes.rs"
        queries.write_text(queries.read_text().replace("    fn query_core(","    pub(super) fn query_core("))
    if adapter: adapter.install(src,skip)
    elif name=="convex":
        sys.path.insert(0,str(harness.resolve()))
        from expressions import inspect
        for file in ("poly","rounded"):
            with (src/"geometry"/(file+".rs")).open("a") as f:
                f.write("\n"+inspect(Path(f.name),(harness/("inspect_"+file+".rs")).read_text()))
    if name=="search":
        # Use the test build's work counter without enabling unrelated
        # test modules in the standalone observer.
        code=target.read_text()
        at=code.index("pub(super) fn turning_advance(")
        counted=code[at:code.index("\n}",at)+2]
        counted=counted.replace("#[cfg(test)]","").replace("fn turning_advance(","fn turning_counted(")
        with target.open("a") as f: f.write("\n"+counted+"\n")
    if (harness/"inspect.rs").exists():
        lane=src/"solver/lanes.rs"
        lane.write_text(lane.read_text().replace("#[cfg(any(test, physics_lanes_check))]","")+"\n"+(harness/"inspect.rs").read_text())
        with (src/"solver/lanes/check.rs").open("a") as f:
            f.write("\n"+(harness/"shadow.rs").read_text())
    if name=="broad":
        phase=src/"broadphase.rs"
        phase.write_text(phase.read_text().replace("    fn read(", "    pub(super) fn read(",1)
                         .replace("    fn owner(", "    pub(super) fn owner(",1))
        with phase.open("a") as f:
            f.write("\nimpl Derived {pub(super) fn check_support(&self)->&[u32]{&self.walk} pub(super) fn seed_walk(&mut self,ids:&[u32]){self.walk=ids.to_vec();}}\n")
        # Observe the test-only cold work counters and the original
        # rejected-candidate seed without enabling unrelated unit tests.
        text=phase.read_text()
        at=text.index("    pub fn cold_candidate(")
        counted=text[at:text.index("\n    }",at)+6]
        counted=counted.replace("fn cold_candidate(","fn observe_cold(")
        counted=counted.replace("#[cfg(test)] (visits, listed)", "cold_seed:u8, (visits, listed)")
        counted=counted.replace("self.cold_seed","cold_seed").replace("#[cfg(test)]","")
        counted=counted.replace("#[cfg(not(test))]\n        let admits = canonical;","")
        counted=counted.replace("#[cfg(not(test))]\n        let seed=false;","")
        with phase.open("a") as f: f.write("\nimpl Derived {\n"+counted+"\n}\n")
    cmd=rust(True)
    if adapter: cmd+=["-Ldependency=.","--extern","group_bridge=libgroup_bridge.rlib"]
    run("env","CARGO_PKG_NAME=exact-game-physics-3d",*cmd,"-Copt-level=0","-Cdebug-assertions=no","--crate-name=observed","--crate-type=rlib",src/"lib.rs","-o","libobserved.rlib")
    (build/"record.rs").write_text("fn main() { observed::run_observer() }\n")
    run(*cmd,"--extern","observed=libobserved.rlib","record.rs","-o","record")
    if skip:
        return {name:run("env","P3_FAULT="+name,"./record") for name in adapter.faults}
    return run("./record")

def project():
    sys.path.insert(0,str(harness.resolve()))
    import project as adapter
    expected=vectors.read_text()
    actual=sample(adapter)
    if actual!=expected:
        (build/"native.txt").write_text(actual)
        diff=next((i for i,(a,b) in enumerate(zip(actual.splitlines(),expected.splitlines())) if a!=b),None)
        raise AssertionError(("native mismatch",diff))
    bypass={}
    for label,skipped in sample(adapter,True).items():
        lines=skipped.splitlines()
        want=expected.splitlines()
        if name=="convex" and label=="seal": want=want[:next(i for i,l in enumerate(want) if l.startswith("sat "))]
        assert len(lines)==len(want)
        caught=sum(a!=b for a,b in zip(lines,want))
        assert caught>0,label
        bypass[label]=caught
    evidence["native_adapter"]=dict(rows=len(actual.splitlines()),bypass_differences=bypass)
    print("native adapter",evidence["native_adapter"],flush=True)
    if hasattr(adapter,"generated"):
        evidence["generated"]=adapter.generated(build,rust,run)
        print("generated",evidence["generated"],flush=True)

def start():
    if sys.argv[2:]==["project"]:
        project()
        return
    if sys.argv[2:]==["sample"]:
        result=sample()
        if vectors.exists():
            old=iter(result.splitlines())
            assert all(row in old for row in vectors.read_text().splitlines())
        vectors.write_text(result)
        print(name,len(result.splitlines()),"recorded")
        return
    check()

def wasm(code,negative=False):
    label="mutant" if negative else "replay"
    (build/(label+".lsrk")).write_text(code)
    stack=["--wasm-ld-arg","-zstack-size=524288"] if name=="packs" else []
    run(laser,"build",label+".lsrk","--lean","--target=wasm32",*stack,"--dev" if negative else "--release","-o",label+".wasm")
    return run("node",root/"oracle/group.mjs",label+".wasm",vectors.resolve(),entry,reject=negative)

def check():
    from collections import Counter
    assert sys.argv[2:] in ([],["audit"],["cases"],["verify"])
    probe=(harness/"replay.lsrk").read_text()
    if name=="broad":
        helper=Path("bodies/oracle/replay.lsrk").read_text()
        probe=helper[:helper.index("fn p3_bt_state")]+helper[helper.index("fn p3_bt_input"):helper.index("fn p3_bt_properties")]+(group/"oracle/resident.lsrk").read_text()+"\n"+probe
    if name=="search":
        helper=Path("bodies/oracle/replay.lsrk").read_text()
        probe=helper[:helper.index("fn p3_bt_properties")]+probe
    if name=="drift":
        helper=Path("bodies/oracle/replay.lsrk").read_text()
        probe=helper[:helper.index("fn p3_bt_state")]+probe
    if name=="packs":
        helper=Path("rows/oracle/replay.lsrk").read_text()
        probe=helper[:helper.index("@export_abi")]+probe
    groups=[name]
    if (harness/"providers").is_file():
        groups=(harness/"providers").read_text().split()+groups
    production=library(groups=groups)
    code=library(extra=probe,groups=groups)+"\n"+probe
    lines=vectors.read_text().splitlines()
    evidence["vectors"]=dict(Counter(l.split()[0] for l in lines))
    evidence["sha256"]=hashlib.sha256(production.encode()).hexdigest()
    evidence["vectors_sha256"]=hashlib.sha256(vectors.read_bytes()).hexdigest()
    wasm_linker()
    count=int(wasm(code))
    assert count==len(lines)
    print(name,"wasm",count,flush=True)
    if sys.argv[2:]==["audit"]:return
    evidence["wasm_vectors"]=count
    tests=[code]
    for i,line in enumerate(lines):
        category,data=line.split()
        text="".join(f"\\x{v:02x}" for v in bytes.fromhex(data))
        tests.append(f'pub fn test_{name}_{category}_{i}() -> bool:\n\tfacets fuel\n\treturn {entry}(b"{text}")==0')
    (build/"suite.lsrk").write_text("\n".join(tests))
    parity=complete(json.loads(run(laser,"test","suite.lsrk","--native-timeout-ms","3600000","--json")),"suite.lsrk")
    assert parity["passed"]==count and parity["failed"]==0
    evidence["three_arm_tests"]=parity["passed"]
    print(name,"three arms",parity["passed"],flush=True)
    if sys.argv[2:]==["cases"]:return
    (build/(name+".lsrk")).write_text(production)
    for target in ("native64","wasm32"):
        j=json.loads(run(laser,"verify",name+".lsrk","--target="+target,"--lean","--json"))
        assert j["ok"] and j["lean_certify_ok"]
        n=j["lean_approved_sites"]
        evidence[target]=dict(approved=n,residual=j["lean_total_sites"]-n)
    if sys.argv[2:]==["verify"]:
        evidence["mode"]="verify"
        (group/"evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
        return
    run(laser,"build",name+".lsrk","--release","--lean","--emit-abi","abi")
    run("clang","-std=c11","-O3","-ffp-contract=off","-c",f"abi/{name}.c","-o","group.o")
    run("ar","rcs","libgroup.a","group.o")
    run("rustc","--edition=2021","--crate-type=rlib","--crate-name=group_bridge",f"abi/{name}.rs",
        "-L.","-lstatic=group","-o","libgroup_bridge.rlib")
    assert sample()==vectors.read_text()
    evidence["rust_vectors"]=len(lines)
    if (harness/"project.py").exists(): project()
    from targeted import targeted
    from seed_cache import check_seeds
    evidence["rejected"]=check_seeds(group,code,evidence,lambda:targeted(group,production,code,entry,wasm))
    (group/"evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")

if __name__=="__main__": start()
