import os,re,shutil,subprocess,tempfile
from pathlib import Path

def probe(work):
    binding=(work/"abi/ordering.rs").read_text()
    def inject(m):
        return m[0]+'\n    if std::env::var("BYPASS").as_deref()==Ok("'+m[1]+'"){return Ok(Default::default())}'
    # Exercise the same public API with a skipped ABI entry, one at a time.
    pattern=r"^pub fn (at_\w+)\(.*\) -> Result<.*\{"
    entries=re.findall(pattern,binding,re.M)
    assert entries
    with tempfile.TemporaryDirectory(dir=work) as d:
        p=Path(d)
        (p/"abi").mkdir()
        (p/"abi/ordering.rs").write_text(re.sub(pattern,inject,binding,flags=re.M))
        for name in ["adapter.rs","order_file.rs","constants.rs"]:
            shutil.copyfile(work/name,p/name)
        shutil.copyfile("oracle/probe.rs",p/"probe.rs")
        subprocess.run(["rustc","--edition=2021","probe.rs","-L",str(work),"-lstatic=ordering","-o","probe"],cwd=p,env=dict(os.environ,ORDER_LIB=str(p)),check=True)
        def run(name,opt):
            with tempfile.TemporaryDirectory(dir=p) as tmp:
                env=dict(os.environ,BYPASS=name)
                env.pop("EXACT_APPLE_ORDER_FILE",None)
                if opt!=None: env["EXACT_APPLE_ORDER_FILE"]=opt
                result=subprocess.run([p/"probe"],cwd=tmp,env=env,stderr=subprocess.PIPE,timeout=30)
                if result.returncode and not name: raise ValueError(result.stderr)
                return result.returncode
        for opt in (None,"","source","missing"):
            run("",opt)
        for entry in entries:
            if not run(entry,"source"): raise ValueError("undetected bypass "+entry)
        return entries
