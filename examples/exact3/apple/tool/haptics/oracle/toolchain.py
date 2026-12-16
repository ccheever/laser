"""Keep macOS SDK and optional compiler linker shims local to Laser."""
from pathlib import Path
import os, shutil, subprocess as sp, sys

def linker_env(work,env):
    # Clang looks up wasm-ld on PATH. rust-lld also selects the WebAssembly
    # driver when invoked with this name, without downloading a toolchain.
    if not shutil.which("wasm-ld",path=env.get("PATH")):
        host=next(x[6:] for x in sp.check_output(["rustc","-vV"],text=True).splitlines() if x.startswith("host: "))
        sysroot=Path(sp.check_output(["rustc","--print","sysroot"],text=True).strip())
        rust_lld=sysroot/"lib/rustlib"/host/"bin/rust-lld"
        if not rust_lld.is_file(): raise RuntimeError("need wasm-ld or rust-lld in the selected Rust toolchain")
        folder=work/"wasm-tools"
        folder.mkdir(exist_ok=True)
        link=folder/"wasm-ld"
        if not link.is_symlink() or link.resolve()!=rust_lld.resolve():
            link.unlink(missing_ok=True)
            link.symlink_to(rust_lld)
        env["PATH"]=str(folder)+os.pathsep+env["PATH"]
    native=env.copy()
    if sys.platform!="darwin": return native
    def locate(*args):
        return sp.check_output(["xcrun",*args],text=True).strip()
    sdk=Path(env.get("AT_SDKROOT") or env.get("SDKROOT") or locate("--show-sdk-path"))
    native["SDKROOT"]=str(sdk)
    # laser test requests ld64.lld. Older LLD cannot read arm64e.x1 in
    # macOS 27 stubs. Use Apple's matching linker for native test links.
    folder=work/"native-tools"
    folder.mkdir(exist_ok=True)
    wrapper=folder/"clang"
    driver=shutil.which("clang",path=env["PATH"])
    assert driver
    wrapper.write_text("#!"+sys.executable+"\nimport os,sys\n"+
        "args=sys.argv[1:]\n"+
        "if '-fuse-ld=lld' in args and not any('wasm32' in a for a in args):\n"+
        "    args.remove('-fuse-ld=lld')\n"+
        "    args+=['-isysroot',os.environ['SDKROOT']]\n"+
        "os.execv("+repr(driver)+",['clang',*args])\n")
    wrapper.chmod(0o755)
    native["PATH"]=str(folder)+os.pathsep+env["PATH"]
    return native
