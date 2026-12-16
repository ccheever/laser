"""Group checks use stock examples and the same Cargo overlay as the root."""
import runpy,hashlib,re,shutil,csv,os,json
from pathlib import Path
import contextlib

@contextlib.contextmanager
def reference(dest):
    with contextlib.ExitStack() as stack:
        for group in entries():
            if (group/"maths.py").exists():
                stack.enter_context(runpy.run_path(str(group/"maths.py"))["reference"](dest))
        yield

def entries():
    with open("GROUPS.tsv") as f:
        for row in csv.DictReader(f,delimiter="\t"):
            folder=Path(row["group"])/"oracle"
            if (folder/"run.py").is_file(): yield folder

def join_cell_tree(dest):
    """Adapt the two old environment calls in the disposable joined crate."""
    style=dest/"kernel/style/src/style"
    bridge=style/"calc/bridge.rs"
    if not bridge.exists() or "fn flattened(n: &Node) -> Vec<u64>" not in bridge.read_text():
        return
    env=style/"env.rs"
    body=env.read_text()
    old="super::calc::bridge::flattened(n, None)"
    if old in body:
        assert body.count(old)==1
        env.write_text(body.replace(old,"super::calc::bridge::flattened(n)"))
    cells=style/"cells.rs"
    body=cells.read_text()
    old='super::calc::bridge::flattened(\n                c.node().expect("resolved comparison tree"),\n                Some(env),\n            )'
    if old in body:
        assert body.count(old)==1
        if "fn cell_tree(" not in bridge.read_text():
            with bridge.open("a") as out:
                out.write(Path("oracle/adapter/cell_tree.rs").read_text())
        cells.write_text(body.replace(old,old.replace("flattened","cell_tree").replace("Some(env)","env")))

def join_child_comparison(root):
    """Use the shared typed loan comparison only in the combined overlay."""
    path=root/'k_build/mask_overlay.rs'
    old="self.{field} != other.{field}"
    body=path.read_text()
    if old not in body:
        assert '/* compare */' not in body, 'check changed storage comparison template'
    else:
        assert body.count(old)==1
        path.write_text(body.replace(old,'typed_child::different(&self.{field}, &other.{field})'))
    diff=root/'k_build/diff_adapter.inc'
    old='self.get(id) != patch.get(id)'
    body=diff.read_text()
    assert body.count(old)==1
    body=body.replace(old, 'typed_child::row_changed(self.get(id), patch.get(id))')
    diff.write_text(body+'\n'+Path('oracle/adapter/typed_child.rs').read_text())
    shutil.copy('shared/oracle/equivalence.rs',root/'examples/typed_inherited.rs')

def install(dest,integrated=False):
    root=dest/"kernel/style"
    for folder in entries():
        if integrated:
            runpy.run_path(str(folder/"overlay.py"))["apply"](dest)
        if (folder/"observe.py").exists():
            runpy.run_path(str(folder/"observe.py"))["install"](root,integrated)
        if (folder/"access.rs").exists():
            with (root/"src/style.rs").open("a") as out:
                out.write("\n"+(folder/"access.rs").read_text())
        if (folder/"reference.inc").exists():
            shutil.copy(folder/"reference.inc",root/"examples"/(folder.parent.name+"_reference.inc"))
        if (folder/"cases.txt").exists():
            shutil.copy(folder/"cases.txt",root/"examples"/(folder.parent.name+"_cases.inc"))
        shutil.copy(folder/"examples.rs", root/"examples"/(folder.parent.name+".rs"))

    if integrated:
        join_cell_tree(dest)
        join_child_comparison(root)
        # Late binding for storage after the unit provider has been installed.
        path = root/"src/style/k_relative.rs"
        text = path.read_text()
        start = text.index("    /// Take `from`'s relative lengths")
        end = text.index("    /// The bytes that tell two styles", start)
        text = text[:start]+text[end:]
        start = text.index("fn pixels(id:")
        end = text.index("#[cfg(test)]", start)
        adapter = Path("oracle/adapter/relative.rs").read_text()
        path.write_text(text[:start]+adapter+"\n"+text[end:])
        runpy.run_path("storage/oracle/overlay.py")["bind_resolved"](dest)

def compare(cargo,folder,stage,env=None):
    tests={}
    for group in entries():
        name=group.parent.name
        result=cargo(folder,"run","-p","exact-kernel-style","--example",name,env=env)
        if folder=="stock" and (group/"maths.py").exists():
            metrics=runpy.run_path(str(group/"maths.py"))["metrics"]
            result,raw=result.split("platform ")
            stage.setdefault("platform",{})[name]=[metrics(r) for r in raw.split("|")]
        ref=(group/"vectors.txt").read_text()
        if result!=ref:
            for i,(one,two) in enumerate(zip(result.splitlines(),ref.splitlines())):
                if one!=two:raise AssertionError((name,i,one,two))
            raise AssertionError((name,len(result),len(ref)))
        stage.setdefault("group_vectors",{})[name]=dict(count=len(result.splitlines()),sha256=hashlib.sha256(result.encode()).hexdigest())
        tests[name]=runpy.run_path(str(group/"run.py"))["tests"]()
    return tests

def generated(cargo,stock,stage,env):
    ex=stock/"kernel/style/examples"
    shutil.copy("oracle/grammar.rs",ex)
    text=(stock/"kernel/style/src/style/viewport.rs").read_text()
    (ex/"viewport.inc").write_text(text[text.index("pub(super) fn parse"):])
    for group in entries():
        if (group/"grammar.rs").exists():
            shutil.copy(group/"grammar.rs",ex/(group.parent.name+".inc"))
    try:
        log=cargo("stock","run","-p","exact-kernel-style","--example","grammar",env=env)
        match=re.fullmatch(r"compared (\d+) seed (\w+)\s*",log)
        assert match and int(match[1])>=1000000,log
        stage["generated_inputs"]=dict(per_entry=int(match[1]),seed=match[2],
            entries="pixel viewport ratio fallback safe_area env cell local_region edge region title_bar segment env_named env_decode cells_of".split())
        print(log.strip(),flush=True)
        shutil.copy("oracle/schema_stress.rs",ex)
        runpy.run_path("storage/oracle/limits.py")["raw_adapter"](ex/"candidate.inc")
        log=cargo("stock","run","-p","exact-kernel-style","--example","schema_stress",env=env)
        accepted,rejected=map(int,log.split())
        assert accepted and rejected and accepted+rejected>=1000000
        stage["generated_schemas"]=dict(accepted=accepted,refused=rejected,seed="261215")
        print("schema",accepted,rejected,flush=True)
        for group in entries():
            if (group/"generated.py").exists():
                runpy.run_path(str(group/"generated.py"))["generated"](cargo,ex,stage,env)
            if (group/"maths.py").exists():
                runpy.run_path(str(group/"maths.py"))["generated"](cargo,ex,stage,env)
    finally:
        # Plain stock tests must not require the candidate library.
        (ex/"grammar.rs").unlink(missing_ok=True)
        (ex/"schema_stress.rs").unlink(missing_ok=True)

def refuse(jobs,run,laser,arms):
    """Run independent negative tests only after their positive controls."""
    def check(item):
        name,path=item
        response=run(laser,"test",path,"--json",rejected=True)
        assert response.strip(), f"no test results for {path.name}"
        result=json.loads(response)
        assert result["failed"]>0 and result["arms"]==arms and not result["ok"],name
        return name
    assert len({path for name,path in jobs})==len(jobs) and jobs
    count=int(os.environ.get("KS_FAULT_JOBS","1"))
    assert count in (1,2)
    if count==1:
        return list(map(check,jobs))
    from concurrent.futures import ThreadPoolExecutor
    with ThreadPoolExecutor(max_workers=count) as pool:
        return list(pool.map(check,jobs))

def mutation_pass(directory,body,fixture,run,laser,arms,work):
    jobs=[]
    original=work/"group_control.lsrk"
    original.write_text(body+"\n"+fixture)
    control=json.loads(run(laser,"test",original,"--json"))
    assert control["ok"] and control["arms"]==arms and control["passed"]>0
    with (directory/"mutations.tsv").open() as inp:
        for name,a,b in csv.reader(inp,delimiter="\t"):
            assert body.count(a)==1 and a!=b,(name,body.count(a))
            mutant=work/("fault_"+name+".lsrk")
            mutant.write_text(body.replace(a,b)+"\n"+fixture)
            jobs.append((name,mutant))
    from refusals import negative
    result=dict(tests=control["passed"],arms=control["arms"])
    result["refused"]=negative(directory.parent.name,work,jobs,run,laser,arms,result)
    return result
