"""Compile each public writer independently with a discarded-answer seed."""
import os
from pathlib import Path
import re


def extract(rust, work):
    wire = (rust/"wire.rs").read_text()
    (work/"writer.rs").write_text("const MAX_COUNT: usize=1<<26;\n" +
        wire[wire.index("struct ReplyWriter {"):wire.index("    /// Meter")] +
        wire[wire.index("    fn check_additional("):wire.index("    #[inline]\n    fn push(&mut self, b:")] + "}\n")
    writer=(work/"writer.rs").read_text()
    bridge=Path("oracle/adapter/wire.rs").read_text()
    (work/"writer_k.rs").write_text(writer[:writer.index("    fn make_room(")] +
        bridge[bridge.index("fn make_room("):bridge.index("fn check_collection_budget(")] + "}\n")

def check(rust,work,abi,run,core):
    extract(rust,work)
    original=rust/"wire/strings.rs"
    os.environ['SHIPPING']=str(original)
    stock=original.read_text()
    adapter=Path('oracle/adapter/strings.rs').read_text()
    signature=r"pub\(super\) fn (write_\w+)\("
    entries=re.findall(signature,stock)
    assert entries and entries==re.findall(signature,adapter)
    program=Path("oracle/writer_check.rs").read_text()
    for name in entries:
        assert name in ("write_latin1","write_utf16"),name
        stock=stock.replace("fn "+name+"(", "fn stock_"+name+"(")
        wide=str(name=="write_utf16").lower()
        program+=f"\n#[test] fn control_{name}() {{ publication({wide}); }}\n"
    (work/"stock.rs").write_text(stock)
    source=work/"writer_check.rs"
    source.write_text(program)
    binding=(abi/"ibx.rs").read_text()
    start=binding.index("pub fn ibx_string(")
    where=binding.index("    Ok(out_ret)",start,binding.index("\n}",start))
    (work/"binding.rs").write_text(binding[:where]+"    crate::intercept(dst);\n"+binding[where:])
    exe=work/"writer_check"

    def build(code,library=abi):
        (work/"client.rs").write_text(code)
        run("rustc","--edition=2024","--test","-O","-Adead_code",source,
            "-L",library,"-lstatic=ibx","-o",exe)

    build(adapter)
    output=run(exe,"--nocapture","--test-threads=1")
    counts={name:int(n) for name,n in re.findall(r"IBX_(X1|X6) (\d+)",output)}
    assert counts.keys()=={"X1","X6"} and min(counts.values())>0
    refused=[]
    for name in entries:
        test="control_"+name
        assert f"test {test} ... ok" in output
        begin=adapter.index("fn "+name+"(")
        opening=adapter.index("{",begin)+1
        end=adapter.index("\n    }",opening)
        body=adapter[opening:end].replace("self.append_text", "scratch.append_text")
        seed=adapter[:opening]+"""
        let mut scratch = ReplyWriter::new(self.limit_bytes);
        scratch.out.extend_from_slice(&self.out);
        let _ = """+body.strip()+f""";
        self.stock_{name}(bytes)"""+adapter[end:]
        build(seed)
        log=run(exe,"--exact",test,"--nocapture","--test-threads=1",expected=101)
        assert "discarded native writer answer" in log and "1 failed" in log and test in log,log
        refused.append(name)
    mutants={}
    for label,old,new,test,diagnostic in [
        ("X1","as_u64(bound+5)<=left","as_u64(bound+5)<left","reservation_boundary","X1 reservation"),
        ("X6","if left>as_u64(dst.len-start)","if left<as_u64(dst.len-start)","destination_clamp","X6 clamp"),
    ]:
        assert core.count(old)==1
        directory=work/label
        directory.mkdir(exist_ok=True)
        variant=directory/"ibx.lsrk"
        variant.write_text(core.replace(old,new))
        run(os.environ["LASER"], "build", variant, "--lean","--release",
            "--static-lib",directory/"libibx.a")
        build(adapter,directory)
        log=run(exe,"--exact",test,"--nocapture","--test-threads=1",expected=101)
        assert diagnostic in log and "1 failed" in log and test in log,log
        mutants[label]=test
    return dict(rejected_variants=mutants,entries=entries,refused=refused,entry_count=len(entries),refused_count=len(refused),
                capacity_pairs=counts["X1"],clamp_pairs=counts["X6"])
