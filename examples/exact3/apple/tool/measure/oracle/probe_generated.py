from pathlib import Path
import shutil,subprocess,os
def compare(work,tree,count):
    inputs=tree/"apple/tool/tests/ratchet_inputs"
    directory=work/"generated-probes"
    directory.mkdir(exist_ok=True)
    code=(inputs/"catalogue.rs").read_text()
    (directory/"catalogue.rs").write_text(code[code.index("use std::"):])
    code=(inputs/"check.rs").read_text()
    (directory/"check.rs").write_text(code[code.index("const INPUT_ROOTS"):code.index("fn input_symbols")])
    for path in ["probes.lsrk","probe_generated.rs"]:
        shutil.copy("oracle/"+path,directory)
    subprocess.run([os.environ["LASER"],"build","probes.lsrk","--release","--lean","--static-lib","libprobes.a","--emit-abi","abi"],cwd=directory,check=True)
    subprocess.run(["rustc","-O","--edition=2021","--cap-lints=allow","probe_generated.rs","-L.","-lstatic=probes","-o","compare"],cwd=directory,check=True)
    n=int(subprocess.check_output(["./compare",str(count)],cwd=directory))
    assert n==count
    return dict(scan=n,formatter=n,inputs=n)
