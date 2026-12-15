"""Select the system linker when testing on Darwin."""
import os
import shutil
import sys


def prepare_linker(work):
    tools = work/"bin"
    tools.mkdir(exist_ok=True)
    if sys.platform=="darwin":
        # LLVM 21 ld64.lld cannot read the Xcode SDK's arm64e.x1 stubs.
        clang = tools/"clang"
        clang.write_text(f"""#!{sys.executable}
import os,sys
cc={shutil.which('clang')!r}
os.execv(cc,[cc]+[arg for arg in sys.argv[1:] if arg!='-fuse-ld=lld'])
""")
        clang.chmod(0o755)
        if not (tools/"ar").exists(): (tools/"ar").symlink_to(shutil.which("llvm-ar"))
        os.environ["PATH"]=str(tools)+":"+os.environ["PATH"]
