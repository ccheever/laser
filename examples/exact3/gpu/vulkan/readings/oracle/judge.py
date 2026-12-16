import controls
"""Exercise the sibling K providers with the actual saved records."""
import json
import os
from pathlib import Path
import re
import shutil
import struct
import subprocess
import sys
import lzma
import group as g
from group import S, run, laser, rust

vendor = Path("vendor/measurements").resolve()
sys.path.insert(0, str(vendor/"oracle"))
import integration
import vectors

def verify(name, code, old, new):
    path = S/(name+".lsrk")
    path.write_text(code)
    args = [laser,"test",path,"--pilot-fuel","200000000","--json"]
    report = json.loads(run(args,name))
    assert report["passed"] == code.count("pub fn test_")
    assert code.count(old)==1
    fault = S/(name+"_fault.lsrk")
    fault.write_text(code.replace(old,new))
    args[2] = fault
    # A compile error must not count as a detected mutation.
    fault_run = subprocess.run(args,text=True,capture_output=True)
    (S/(name+"-mutation.log")).write_text(fault_run.stdout+fault_run.stderr)
    assert fault_run.returncode==1, fault_run.stderr
    g.commands.append(dict(command=" ".join(map(str,args)).replace(laser,"$LASER").replace(str(S),"$S"),exit=1))
    failed = json.loads(fault_run.stdout)
    import laser_report
    laser_report.check(failed,fault,fault=True)
    return dict(passed=report["passed"],arms=report["arms"],mutation=[old,new],failed=failed["failed"])

def save(name, data):
    path = Path("oracle")/(name+".xz")
    assert lzma.decompress(path.read_bytes())==data

def frame_cases(ws, raw):
    ref = rust/"gpu/measurements"
    harvest = S/"frames"
    harvest.mkdir(exist_ok=True)
    for f in ("admission.rs","frame_bar.rs"):
        shutil.copyfile(ref/f,harvest/f)
    src = (ws/"vulkan/tests/support/frame_bar_tests.rs").read_text()
    # Reuse the Rust helpers to generate the six records in test order.
    src += """
pub fn inputs() {
    use std::io::Write;
    for sample in [AFTER,BEFORE] {
        let bare=without_blocks(sample);
        for s in [sample,&bare,&with_held_rows(&bare)] {
            std::io::stdout().write_all(&u32::try_from(s.len()).unwrap().to_le_bytes()).unwrap();
            std::io::stdout().write_all(s.as_bytes()).unwrap();
        }
    }
}
"""
    (harvest/"cases.rs").write_text(src)
    (harvest/"emit.rs").write_text('#[path="admission.rs"] mod judge; mod cases; fn main(){cases::inputs()}')
    shutil.copyfile(vendor/"oracle/records.rs",harvest/"records.rs")
    data = b""
    for name in ("emit","records"):
        run(["rustc","-Awarnings","--edition=2024",harvest/(name+".rs"),"-o",harvest/name],name+"-build")
        data = subprocess.check_output([harvest/name],input=data)
    g.commands.append(dict(command="$S/frames/emit | $S/frames/records",exit=0))
    save("frames",data)
    rows = list(vectors.unpack(data))
    assert len(rows)==6
    code = raw+(vendor/"oracle/replay.lsrk").read_text()+"".join(vectors.cases(rows))
    return verify("frame_records",code,"if state.held==0: return gm_issue(12)","if state.held==0: return gm_issue(14)")

def tables(ws):
    tests = ws/"vulkan/tests"
    src = (tests/"support/launch_table_tests.rs").read_text()
    clause = "    micros.sort_unstable();"
    assert src.count(clause)==1
    src = src.replace(clause,'''    let before=micros.clone();
    micros.sort_unstable();
    let n=micros.len();
    use std::io::Write;
    writeln!(std::fs::OpenOptions::new().create(true).append(true).open(env!("MEDIANS")).unwrap(),
        "[\\"{}\\",{:?},{}]",std::thread::current().name().unwrap(),before,micros[(n-1)/2]+micros[n/2]).unwrap();''')
    (tests/"support/capture.rs").write_text(src)
    (tests/"capture.rs").write_text((tests/"admission.rs").read_text().replace("support/launch_table_tests.rs","support/capture.rs"))
    path = S/"micros"
    path.unlink(missing_ok=True)
    run(["rustc","--edition=2024","--test",tests/"capture.rs","-o",S/"tables"],"tables-build",
        env={"MEDIANS":str(path),"CARGO_MANIFEST_DIR":str(ws/"vulkan")})
    stats = integration.count(run([S/"tables","launch_table_tests::","--test-threads=1"],"tables"))
    rows = list(map(json.loads,path.read_text().splitlines()))
    assert {x[0] for x in rows}=={t.removesuffix(" - should panic") for t in stats["tests"]}
    save("micros",path.read_bytes())
    # The processor median is exact for these integer microseconds and half units.
    code = Path("../processor/processor.lsrk").read_text()+"\n"
    unique = dict.fromkeys((tuple(r),m) for _,r,m in rows)
    for i,(values,twice) in enumerate(unique):
        assert 0<=min(values)<=max(values)<2**52
        data = vectors.literal(struct.pack("<"+"d"*len(values),*values))
        n = len(values)
        code += f'''pub fn test_gv_readings_median_{i}() -> bool:
\tlet values={data}
\tvar q: FixedArray[u64,{n+3}]=fixed_new()
\tfor i in 0..<{n}:
\t\tq[3+i]=values.read_u64_le(8*i)
\tif gv_processor_spread(edit q:q.as_mut_slice())!=0: return false
\treturn f64_from_bits(q[0])*2.0=={twice}.0
'''
    return dict(cases=stats["passed"],calls=len(rows),**verify("medians",code,"let median=(a+b)/2.0","let median=(a+b)/3.0"))

def check():
    ws = S/"gpu"
    ref = rust/"gpu/measurements"
    order = (vendor/"order").read_text().split()
    raw = "".join(re.sub(r"(?m)^from .*\n","",(vendor/f).read_text()).replace("pub record ","record ")+"\n" for f in order)
    src = raw+(vendor/"pages.lsrk").read_text().replace("pub record ","record ")
    src += (vendor/"wide.lsrk").read_text()+(vendor/"admit.lsrk").read_text()
    (S/"measure.lsrk").write_text(src)
    lean = run([laser,"build",S/"measure.lsrk","--release","--lean","--emit-abi",S/"judge","--static-lib",S/"libmeasure.a"],"measure")
    result = dict(lean=re.search(r"\d+/\d+ CheckIr",lean)[0])
    args = ["cargo","rustc","--offline","--locked","--manifest-path",ws/"Cargo.toml","-p","exact-gpu-vulkan","--test","admission","--message-format=json"]
    entries = controls.instrument(S/"judge/measure.rs",(vendor/"oracle/adapter").glob("*.rs"),"gm_")
    admission = ws/"vulkan/tests/admission.rs"
    original = admission.read_text()
    # Exercise the invalid-reading panic through each implementation.
    admission.write_text(original + """
#[test]
fn readings_invalid_limit() {
    for value in [0., -1., f64::NAN, f64::INFINITY] {
        for pair in [[1., value],[value,1.]] {
            let result = std::panic::catch_unwind(|| {
                judge::judge_by([("boundary", 1.)], [Some(pair)]);
            });
            let text = result.unwrap_err().downcast::<String>().unwrap();
            assert_eq!(*text,"invalid boundary reading");
        }
    }
}
""")
    for which in ("stock","k"):
        flags = []
        if which=="k":
            old = Path.cwd()
            os.chdir(vendor)
            try:
                integration.adapter(ref,ws/"measurements")
            finally:
                os.chdir(old)
            flags = ["--","-Coverflow-checks=yes","--cfg","gm_checked",f"-Lnative={S}","-lstatic=measure"]
        log = run(args+flags,"admission-build-"+which,env={"GM_ABI":str(S/"judge/traced.rs")})
        exe, = [m["executable"] for m in map(json.loads,log.splitlines()) if m.get("executable") and m["target"]["name"]=="admission"]
        if which=="k":
            log,result["controls"] = controls.compare(exe,"admission-k",entries)
        else:
            log = run([exe,"--test-threads=1"],"admission-stock")
        result[which] = integration.count(log)
    admission.write_text(original)
    assert result["stock"]==result["k"]
    assert not result["controls"]["unreached"]
    result["additional"] = ["readings_invalid_limit"]
    del result["stock"]["tests"]
    shutil.copytree(ref,ws/"measurements",dirs_exist_ok=True)
    result["frames"] = frame_cases(ws,raw)
    result["reports"] = admission_records(ws,raw)
    result["tables"] = tables(ws)
    result["generated"] = generated_records(ref)
    return result

def admission_records(ws,raw):
    """Tap the Rust judge's input in a disposable copy after both intact runs."""
    m = ws/"measurements"
    file = m/"admission.rs"
    signature = "fn rows(record: &str) -> Rows {"
    stock = file.read_text()
    assert stock.count(signature)==1
    tap = '''
    if !std::thread::current().name().unwrap().contains("::") {
        use std::io::Write;
        let mut f=std::fs::OpenOptions::new().append(true).create(true).open(env!("GV_RECORDS")).unwrap();
        f.write_all(&u32::try_from(record.len()).unwrap().to_le_bytes()).unwrap();
        f.write_all(record.as_bytes()).unwrap();
    }
'''
    path = S/"records.bin"
    path.unlink(missing_ok=True)
    file.write_text(stock.replace(signature,signature+tap))
    try:
        run(["rustc","--edition=2024","--test",ws/"vulkan/tests/admission.rs","-o",S/"admit_capture"],"capture-build",
            env={"GV_RECORDS":str(path),"CARGO_MANIFEST_DIR":str(ws/"vulkan")})
        run([S/"admit_capture","--skip","::","--test-threads=1"],"capture")
    finally:
        file.write_text(stock)
    records = {}
    data = path.read_bytes()
    i=0
    while i<len(data):
        n=struct.unpack_from("<I",data,i)[0]
        records[data[i:i+4+n]]=None
        i+=4+n
    assert i==len(data) and len(records)>2
    data = subprocess.check_output([S/"frames/records"],input=b"".join(records))
    g.commands.append(dict(command="$S/frames/records < distinct admission records",exit=0))
    save("admission",data)
    cases = list(vectors.unpack(data))
    code = raw+(vendor/"oracle/reports.lsrk").read_text()
    for i,row in enumerate(cases):
        a,b,c=[vectors.literal(x+b"\n" if x and x!=b"!panic" else x) for x in row[7:]]
        code += f'''pub fn test_gv_readings_report_{i}() -> bool:
\tlet record_text={vectors.literal(row[0])}
\treturn gm_replay_reports(s:record_text,a:{a},b:{b},c:{c})
'''
    return verify("judgments",code,"if i==3 or i==4: return 0.5","if i==3 or i==4: return 0.9")

def generated_records(ref):
    """Use the upstream measurements generator against this exact vendored judge."""
    work = S/"generated-records"
    stock,adapt = work/"stock",work/"adapt"
    for d in (stock,adapt):
        d.mkdir(parents=True,exist_ok=True)
    for name in ("admission.rs","frame_bar.rs","frame_bar_tests.rs"):
        shutil.copyfile(ref/name,stock/name)
    old = Path.cwd()
    try:
        os.chdir(vendor)
        integration.adapter(ref,adapt)
    finally:
        os.chdir(old)
    with (adapt/"admission.rs").open("a") as f:
        f.write("\npub fn utf8(raw:&[u8])->bool {gm_readings(raw,&mut [0;102]).unwrap()!=u32::MAX}\n")
        f.write("pub fn check_loan(a:usize,b:usize,c:usize){frame_bar::check_loan(a,b,c)}\n")
    shutil.copyfile(vendor/"oracle/generated.rs",work/"generated.rs")
    result = {}
    for setting,debug,n in (("yes","no",1_000_000),("no","yes",32768)):
        flags = ["--cfg","gm_checked"] if setting=="yes" else []
        run(["rustc","-Awarnings","--edition=2024","-O","-Cdebug-assertions="+debug,
             "-Coverflow-checks="+setting,*flags,work/"generated.rs",f"-Lnative={S}",
             "-lstatic=measure","-o",work/"exercise"],"records-build-"+setting,
            env={"GM_ABI":str(S/"judge/measure.rs")})
        out = run([work/"exercise",str(n)],"records-generated-"+setting)
        rows = {key:dict(inputs=int(total),refusals=int(bad))
                for key,total,bad in map(str.split,out.splitlines())}
        assert len(rows)==9
        for key,row in rows.items():
            if key not in ("float_triples","row_boundaries"):
                assert row["inputs"]>=n and row["refusals"]>0,(key,row)
        result[setting] = rows
    return result
