"""The stock answer is wrong only in a build with a deliberately changed K reply."""
from pathlib import Path
import os
import re
import shutil


def function(source, name):
    start=re.search(r"\bfn "+name+r"(?:<\w+>)?\(",source).start()
    brace=source.index("{",start)
    depth=1
    for i in range(brace+1,len(source)):
        depth+=(source[i]=="{")-(source[i]=="}")
        if not depth:
            return source[start:brace],source[brace:i+1]
    raise ValueError(name)


def check(work,laser,run):
    trial=work/"challenge"
    trial.mkdir(exist_ok=True)
    for name in ("link","digest","gm_archive","gm_revision"):
        shutil.copyfile(work/(name+".lsrk"),trial/(name+".lsrk"))
    for path in ("shared/gm_callbacks", "native/native_host", "native/native_present"):
        shutil.copyfile(Path("..",path+".lsrk"),trial/(Path(path).name+".lsrk"))
    link=trial/"link.lsrk"
    link.write_text('from "gm_callbacks.lsrk" import gm_open_cached, gm_serialized\n'+
                    link.read_text()+"""
pub fn gm_challenge_callbacks() -> bool:
\treturn gm_open_cached(status: 1,handle: 1)==0 and gm_serialized(status: 0,probe_ok: false,consumed: false)==0
""")
    for file,edits in {
        "gm_callbacks":[("gm_is_ok): return handle","gm_is_ok): return 0"),
                        ("if probe_ok and consumed: return 1","if probe_ok and consumed: return 2")],
        "gm_archive":[
            ("edit dst: key)","edit dst: key)\n\tkey[0]=key[0]^1"),
            ("output[n-32+i]=hash[i]","output[n-32+i]=hash[i]\n\toutput[0]=output[0]^1"),
            ("return n\n\n// The previous","return 0\n\n// The previous"),
            ("if previous==0: return 1","if previous==0: return 0"),
            ("if previous==5: return 6","if previous==5: return 0")],
        "digest":[("  return 32\n\n// The first digest", "  if size==3: digest[0]=digest[0]^1\n  return 32\n\n// The first digest"),
                  ("  if gpu.len==0: return 40","  if gpu.len==0:\n    header[0]=header[0]^1\n    return 40"),
                  ("header[72]=as_u8(families)", "header[72]=as_u8(families)^1"),
                  ("return header.eq_at", "return not header.eq_at")],
        "gm_revision":[("return 2","return 0")],
    }.items():
        p=trial/(file+".lsrk")
        src=p.read_text()
        for old,new in edits:
            assert src.count(old)==1,old
            src=src.replace(old,new)
        p.write_text(src)
    run([laser,"build",trial/"link.lsrk","--release","--lean",
         "--emit-abi",trial/"abi","--static-lib",trial/"libchallenge.a"],"challenge-build.log")
    source="\n".join(p.read_text() for p in sorted(Path("oracle/adapter").glob("*.rs")))
    # Derive the inventory from the production functions which enter a binding.
    entries=[n for n in re.findall(r"\bfn (\w+)(?:<\w+>)?\(",source)
             if re.search(r"gm_\w+::gm_",function(source,n)[1])]
    calls={
        "cached_open":"let _ = challenge_cached_open(opened.as_ref().map(|v|v.as_ref().map_err(Clone::clone)).map_err(Clone::clone));",
        "serialized_result":"let _ = challenge_serialized_result(report.clone());",
        "key_for":"let artifacts: Vec<_> = artifacts.collect(); let _ = challenge_key_for(build,gpu,families,artifacts.iter().copied()); let artifacts=artifacts.into_iter();",
        "envelope":"let _ = challenge_envelope(key,data.clone());",
        "payload":"let _ = challenge_payload(bytes,key);",
        "publish":"let _ = challenge_publish(staged,path);",
        "discard_after":"let _ = self.challenge_discard_after(|| ());",
        "stream_hash":"let _=challenge_stream_hash(parts);",
        "wide_key":"let _=challenge_wide_key(build,gpu,families,seals);",
        "wide_envelope":"let _=challenge_wide_envelope(key,data.clone());",
        "wide_payload":"let _=challenge_wide_payload(bytes,key);",
        "matches":"let _ = self.challenge_matches(path,key);",
    }
    assert set(entries)==calls.keys() and len(entries)==len(calls),entries
    original=(work/"original.rs").read_text()
    driver=Path("oracle/challenge.rs").read_text()
    archive=Path(os.environ["RUST_TREE"],"gpu/metal/src/archive.rs").read_text()
    driver=driver.replace("// UNSAVED",archive[archive.index("enum Unsaved {"):archive.index("impl Unsaved {")])
    stock=(work/"reference.rs").read_text().replace("fn main()","fn unused_main()")
    for entry in [None,*entries]:
        adapter=source
        if entry:
            signature,body=function(source,entry)
            stock_call={
                "cached_open":"opened.ok().and_then(Result::ok)",
                "serialized_result":"""match report {
                    Ok(()) => Ok(()),
                    Err((text,true,true)) => Err(Unsaved::Refused(text)),
                    Err((text,_,_)) => Err(Unsaved::Failed(text)),
                }""",
                "stream_hash":"super::sha256(&parts.concat())",
                "wide_key":"super::key_for(build,gpu,families,seals.chunks_exact(32).map(|s|s.try_into().unwrap()))",
                "wide_envelope":"super::envelope(key,data)",
                "wide_payload":"super::payload(bytes,key)",
            }
            native=stock_call[entry] if entry in stock_call else function(original,entry)[1]
            hidden=signature.replace("fn "+entry,"fn challenge_"+entry)
            replacement=hidden+body+"\n"+signature+"{"+calls[entry]+native+"}"
            adapter=adapter.replace(signature+body,replacement)
        path=work/"probe.rs"
        path.write_text(stock+driver.replace("// ADAPTER",adapter))
        run(["rustc","--edition=2024","-Awarnings",path,"-L",trial,"-lstatic=challenge",
             "-o",work/"probe"],f"compile-{entry}.log")
        out=run([work/"probe"],f"probe-{entry}.log",negative=bool(entry))
        if entry:
            assert "stock result: "+entry in out,out
    return dict(entries=len(entries),refused=entries)
