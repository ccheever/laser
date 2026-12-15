"""Create an ephemeral workspace. Only replace production code, keeping the test text."""
from pathlib import Path
import os,re,shutil

here=Path(__file__).resolve().parent

def replace_methods(original):
    forwarding=[]
    for name,args in re.findall(r'pub fn (\w+)\(&mut self(.*?)\) -> &mut Self',original):
        if name in {"op","place","jump","jump_if_false","jump_if_none","each_item","simple"}:
            continue
        values=["0"]
        for key,ty in re.findall(r'(\w+): (\w+)',args):
            suffix={"u16":" as u32","u32":"","f64":".to_bits()","bool":"","Stdlib":" as u32"}
            values.append(key+suffix.get(ty,".0"))
        forwarding.append(f"""
    pub fn {name}(&mut self{args})->&mut Self{{
        assert!(self.0.get_mut().emit_{name}({','.join(values)}).unwrap());
        self
    }}""")
    assert len(forwarding)==29,forwarding
    return 'impl Asm {\n'+'\n'.join(forwarding)+'\n}\n'

def copy_reference(work,rust):
    tree=work/"overlay"
    # A regular copy keeps every source and build out of the reference tree.
    if not tree.exists():
        target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
        def ignore(folder,names):
            return [n for n in names if n in {".git","target"} or (Path(folder)/n)==target]
        shutil.copytree(rust,tree,symlinks=True,ignore=ignore)
    return tree

def runtime(run,work,tree,label):
    tests=tree/"plan/tests"
    module=tests/"code_vectors"
    module.mkdir()
    for file in ("vectors.rs","pages.rs","graph.rs"):
        shutil.copyfile(here.parent/file,module/file)
    probe=tests/"plan_code_audit.rs"
    shutil.copyfile(here.parent/"audit.rs",probe)
    answers=work/label
    answers.mkdir()
    os.environ["PLAN_ANSWERS"]=str(answers)
    log=run(3,"cargo","test","--offline","--locked","--release","-p","exact-plan","--test","plan_code_audit",
            cwd=tree,log=label+".log")
    assert "2 passed; 0 failed" in log
    expected={f.name for f in work.glob("*.bin")}-{"layout.bin","schema.bin"}
    assert {f.name for f in answers.glob("*.bin")}==expected
    for name in expected:
        assert (answers/name).read_bytes()==(work/name).read_bytes(),name
    probe.unlink()
    shutil.rmtree(module)
    return len(expected)

def prepare(run,work,rust):
    tree=copy_reference(work,rust)
    plan=tree/"plan"
    for name in ["asm","bytecode","unsettled"]:
        path=plan/"src"/(name+".rs")
        original=(rust/"plan/src"/path.name).read_text()
        source=(here/path.name).read_text()
        if name=="asm":
            head=original.split("#[derive(Debug, Default)]")[0]
            source=head+"pub struct Asm(RefCell<Session>);\n"+source+replace_methods(original)
        else:
            if name=="bytecode":
                head=original.split("/// Decode the instruction")[0]
                page=original[original.index("/// The field concatenated"):original.index("/// Accept only")]
                source=head+page+source
            tests=original[original.index("#[cfg(test)]"):]
            source+="\n"+tests
            assert source.endswith(tests)
        path.write_text("#![allow(missing_docs, unused_imports)]\n"+source)
    for name in ["check_code.rs","validate.inc"]:
        shutil.copyfile(here/name,plan/"build"/name)
    build=(rust/"plan/build.rs").read_text()
    marker="check_code::write_check_code(&mut w, &all_enums, &table_names);"
    assert build.count(marker)==1
    (plan/"build.rs").write_text(build.replace(marker,marker[:-2]+", &schema.opcodes);"))
    ffi=tree/"plan-code-k"
    ffi.mkdir(exist_ok=True)
    (ffi/"Cargo.toml").write_text('[package]\nname="plan-code-k"\nversion="0.0.1"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    (ffi/"lib.rs").write_text((work/"ownerabi/owner.rs").read_text())
    (ffi/"build.rs").write_text('fn main(){println!("cargo:rustc-link-search=native={}",env!("PLAN_CODE_LIB"));println!("cargo:rustc-link-lib=static=owner");}\n')
    dep='plan-code-k = { path = "../plan-code-k" }'
    manifest=(rust/"plan/Cargo.toml").read_text().replace("[dependencies]","[dependencies]\n"+dep)
    manifest=manifest.replace("[build-dependencies]","[build-dependencies]\n"+dep)
    (plan/"Cargo.toml").write_text(manifest)
    lock=(rust/"Cargo.lock").read_text()
    at=lock.index('dependencies = [',lock.index('name = "exact-plan"'))+len('dependencies = [')
    (tree/"Cargo.lock").write_text(lock[:at]+'\n "plan-code-k",'+lock[at:]+'\n[[package]]\nname = "plan-code-k"\nversion = "0.0.1"\n')
    os.environ["PLAN_CODE_LIB"]=str(work)
    return tree
