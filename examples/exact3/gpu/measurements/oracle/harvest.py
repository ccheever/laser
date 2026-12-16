"""Capture records at the original tests' call sites in a disposable copy."""
from pathlib import Path
import os, struct, subprocess, shutil, re
def harvest(ref,work,run):
    dest=work/"capture"
    dest.mkdir(exist_ok=True)
    for p in ("admission.rs","frame_bar_tests.rs","frame_bar.rs"):
        s=(ref/p).read_text()
        if p=="admission.rs":
            s=s.replace("fn rows(record: &str) -> Rows {","fn rows(record: &str) -> Rows {\n    capture(record);")
            s+="\n"+Path("oracle/capture.rs").read_text()
        if p=="frame_bar_tests.rs":
            s=s.replace("fn said(record: &str) -> Vec<String> {","fn said(record: &str) -> Vec<String> {\n    super::super::capture(record);")
            s=s.replace("    record.lines().for_each(","    super::super::capture(&record);\n    record.lines().for_each(")
        (dest/p).write_text(s)
    out=dest/"samples"
    out.write_bytes(b"")
    os.environ["GM_RECORDS"]=str(out)
    run("rustc","--edition=2024","--test",dest/"admission.rs","-o",dest/"tests")
    log=run(dest/"tests","--test-threads=1")
    data=out.read_bytes()
    rows={}
    while data:
        n=struct.unpack_from("<I",data)[0]
        rows[data[4:4+n]]=None
        data=data[4+n:]
    for file in ("metal/admission.tsv","vulkan/admission.tsv","vulkan/admission-pixel-5.tsv"):
        rows[(ref.parent/file).read_bytes()]=None
    packed=b"".join(struct.pack("<I",len(r))+r for r in rows)
    (work/"inputs").write_bytes(packed)
    return int(re.search(r"test result: ok\. (\d+)",log)[1]),len(rows)
