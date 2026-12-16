from pathlib import Path
import integration,os,shutil

def prepare(ref,work,abi):
    for name in ["stock","adapt"]:
        (work/name).mkdir(exist_ok=True)
    for name in ["admission.rs","frame_bar.rs","frame_bar_tests.rs"]:
        shutil.copyfile(ref/name,work/"stock"/name)
    integration.adapter(ref,work/"adapt")
    with (work/"adapt/admission.rs").open("a") as f:
        f.write("\npub fn utf8(raw:&[u8])->bool {gm_readings(raw,&mut [0;102]).unwrap()!=u32::MAX}\n")
    os.environ["GM_ABI"]=str(abi/"measure.rs")

def trials(ref,work,abi,run,n):
    prepare(ref,work,abi)
    shutil.copyfile("oracle/generated.rs",work/"generated.rs")
    from vectors import unpack, lzma
    import struct
    inputs=work/"streamed.bin"
    inputs.write_bytes(b"".join(struct.pack("<Q",len(row[0]))+row[0] for row in
        unpack(lzma.decompress(Path("oracle/records.xz").read_bytes()))))
    os.environ["GM_STREAM_RECORDS"]=str(inputs)
    results={}
    for setting,debug,flags in [("yes","no",["--cfg","gm_checked"]),("no","yes",[])]:
        count=n if setting=="yes" else min(n,32768)
        run("rustc","-Awarnings","--edition=2024","-O","-Cdebug-assertions="+debug,"-Coverflow-checks="+setting,*flags,work/"generated.rs","-Lnative="+str(abi),"-lstatic=measure","-o",work/"generated")
        rows=run(work/"generated",str(count)).splitlines()
        observed={name:dict(inputs=int(total),refusals=int(bad)) for name,total,bad in map(str.split,rows)}
        assert len(observed)==10 and observed["streamed"]["inputs"]>0 and all(v["inputs"]>=count and v["refusals"] for k,v in observed.items() if k not in ("float_triples","row_boundaries","streamed"))
        results[setting]=observed
    return results
