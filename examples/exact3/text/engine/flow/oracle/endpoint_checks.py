"""Compare retained endpoint storage and exercise the native ABI on sampled survivors."""
from pathlib import Path
import subprocess
import tempfile
import native_sample as native
import check as q


def test(replay):
    name="item_owner"
    unit=native.units[name]
    body=(q.here/(name+".lsrk")).read_text()
    source=(q.scratch/(unit+".lsrk")).read_text()
    assert source.count(body)==1
    owner="TeItemsOwner"
    code="item_endpoints.rs"
    # This test-only observer catches needless wide rows even if projection
    # happens to return the same bytes. The production ABI remains unchanged.
    source+="\n\tfn wide_rows() -> u32:\n\t\tfacets no_gc\n\t\treturn wide.len\n"
    with tempfile.TemporaryDirectory(dir=q.scratch) as d:
        base=Path(d)
        root=base/"mutant"
        root.mkdir()
        (base/(unit+".lsrk")).write_text(source)
        def run(*args):
            subprocess.run(args,cwd=base,check=True,capture_output=True)
        run(q.laser,"build",unit+".lsrk","--owner",owner,"--lean","--release",
            "--emit-abi",unit,"--static-lib","liboriginal.a")
        binding=(base/unit/(unit+".rs")).read_text()
        (base/"fixed.rs").write_text("#[allow(dead_code,unused_imports)] mod binding {\n"+binding+
                                     "\n}\n"+(q.oracle/code).read_text())
        (base/"fixed.c").write_text("extern void test_flow(void); int main(void) { test_flow(); }\n")
        run("rustc","--edition=2021","--crate-type=staticlib","-O","fixed.rs","-o","libfixed.a")
        prior=native.scratch
        native.scratch=base
        baseline=native.link(root,unit,source,base)
        assert baseline.returncode==0,baseline.stderr
        if not replay:
            native.scratch=prior
            print("Mapped item owner guards passed",flush=True)
            return 0
        from recheck import faults
        survived=0
        seen=set()
        for number,old,new,column,changed in faults(name):
            if changed in seen:
                continue
            seen.add(changed)
            proc=native.link(root,unit,source.replace(body,changed),base)
            if proc.returncode:
                assert "panicked at" in proc.stderr,proc.stderr
            survived+=int(proc.returncode==0)
            print(name,number,old,new,column,"refused" if proc.returncode else "SURVIVED",sep="\t",flush=True)
        native.scratch=prior
        return survived


if __name__=="__main__":
    test(False)
