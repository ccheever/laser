"""Full-size forced-check native replay, including the long page owners."""
import os
from run import API, OUT, RUST, run


def replay():
    folder=OUT/"sanitized"
    folder.mkdir(exist_ok=True)
    flags=["-fsanitize=address,undefined","-fno-sanitize-recover=all"]
    run("clang","-O1","-g","-ffp-contract=off","-std=c11",*flags,"-c",OUT/"layout.c","-o",folder/"layout.o")
    run("llvm-ar","rcs",folder/"liblayout.a",folder/"layout.o")
    run("rustc","--edition=2024","-Copt-level=3","-Clinker=clang",*[f"-Clink-arg={f}" for f in flags],
        f"-Lnative={folder}","-lstatic=layout",API/"oracle/read.rs","-o",folder/"read",cwd=RUST)
    run(folder/"read",OUT/"cases.bin",OUT/"marks.bin",OUT/"pages.bin",OUT/"maps.bin")


if __name__=="__main__":
    os.environ["LA_BINDING"]=str(OUT/"layout.rs")
    replay()
