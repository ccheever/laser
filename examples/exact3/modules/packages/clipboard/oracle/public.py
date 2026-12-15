"""Link the stock crate and adapter in one Cargo example with disjoint C names."""
import json
from pathlib import Path
import shutil
import subprocess
import tempfile

def compare(crate, tree, work, env, stage):
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        saved=Path(tmp)/"installed"
        crate.rename(saved)
        try:
            source=Path(env["RUST_TREE"])/"modules/packages/clipboard"
            shutil.copytree(source,crate)
            (crate/"src/lib.rs").touch()
            examples=crate/"examples"
            examples.mkdir()
            for name in ["kernel.rs","constants.rs","sanitize.rs","writer.rs"]:
                shutil.copyfile(saved/"src"/name,examples/name)
            # The linked reference exports the unmangled names. Only remove
            # export attributes from the adapter and expose its VM dispatch.
            apple=(saved/"src/apple_writer.rs").read_text().replace("#[no_mangle]","")
            (examples/"apple_writer.rs").write_text(apple)
            ffi=(saved/"src/ffi.rs").read_text().replace("#[no_mangle]","")
            (examples/"ffi.rs").write_text(ffi+"""
pub(super) fn vm_probe(bytes:&[u8],png:bool)->(u64,Option<Vec<u8>>) {
    dispatch(bytes,true,png)
}
""")
            generator=Path("oracle/generated.rs").read_text().split("fn main()")[0]
            generator=generator[generator.index("const SEED:"):]
            (examples/"generator.inc").write_text("use exact_pkg_clipboard as stock;\n"+generator)
            shutil.copyfile("oracle/public.rs",examples/"public.rs")
            cmd=["cargo","rustc","--release","--offline","--locked","-p","exact-pkg-clipboard",
                 "--example","public","--","-Lnative="+str(work),"-lstatic=clipboard"]
            stage["commands"].append(" ".join(cmd).replace(str(work),"$WORK"))
            subprocess.run(cmd,cwd=tree,env=env,check=True)
            stage["commands"].append("$CARGO_TARGET_DIR/release/examples/public")
            exe=Path(env["CARGO_TARGET_DIR"]).resolve()/"release/examples/public"
            result=json.loads(subprocess.check_output([exe],cwd=tree,env=env,text=True))
            assert all(result[k]>=1_000_000 for k in ("html","png","invalid_utf8","writer","writer_invalid_utf8"))
            stage["byte_c_and_vm_dispatch"]=result
            print("Public API",result,flush=True)
        finally:
            if crate.exists():
                shutil.rmtree(crate)
            saved.rename(crate)
