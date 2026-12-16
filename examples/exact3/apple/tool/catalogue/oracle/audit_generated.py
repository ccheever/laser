"""Build the audit generator alongside the release K ABI in scratch."""
import hashlib
import os
from pathlib import Path
import shutil
import subprocess


def compare(work):
    original=Path(os.environ["RUST_TREE"])/"apple/tool/src/build"
    def get(file, signature):
        text=(original/file).read_text()
        pos=text.index(signature)
        return text[pos:text.index("\n}",pos)+2]+"\n"
    env=get("catalogue_recipe.rs","pub(super) fn declared_build_environment(")
    functions="".join(get("catalogue_audit.rs", signature) for signature in [
        "pub(super) fn check_build_environment(", "pub(super) fn normalize(",
        "fn dependency_record(", "fn dependencies("])
    (work/"environment_reference.rs").write_text("mod recipe {\n"+env+"}\nuse recipe::declared_build_environment;\n")
    (work/"audit_reference.rs").write_text(functions)
    shutil.copyfile("oracle/audit_generated.rs",work/"audit_generated.rs")
    cmd=["rustc","--edition=2021","-O","audit_generated.rs","-L.","-lstatic=catalogue","-o","audit_generated"]
    subprocess.run(cmd,cwd=work,check=True)
    count=int(subprocess.check_output([work/"audit_generated"],cwd=work,text=True))
    assert count>=1_000_000
    print("Generated comparisons per audit reader",count,flush=True)
    files=["audit_generated.rs","environment_reference.rs","audit_reference.rs","catalogue.lsrk","libcatalogue.a","abi/catalogue.rs"]
    return dict(comparisons_per_reader=count,seed="451a42cd6b170191",command=" ".join(cmd),
                rustc=subprocess.check_output(["rustc","--version"],text=True).strip(),
                sha256={f:hashlib.sha256((work/f).read_bytes()).hexdigest() for f in files})
