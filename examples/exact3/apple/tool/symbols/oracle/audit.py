import os, subprocess, re, shutil
from pathlib import Path

def bypass(work,flags,run):
    os.environ["SYMBOL_WORK"]=str(work)
    code=Path("oracle/adapter/ledger.rs").read_text()
    shutil.copyfile("oracle/adapter/probe.rs",work/"probe.rs")
    entries = ["rust_crate","group","of_link_map","live_symbols","components","executable_bytes","check",
               "forbidden","findings","copied_engine_findings","named_only","table","of_bundle","product_link_map"]
    # Only the faulted copy contains bypasses. Use a single binary and
    # select one early return per run, keeping the host and inputs fixed.
    for entry in entries:
        pattern=r'\bfn '+entry+r'\s*\([^{}]*?\)[^{]*\{'
        match=re.search(pattern,code)
        if not match: raise ValueError(entry)
        value="Default::default()"
        if entry in ["of_link_map","live_symbols","of_bundle","product_link_map"]: value="Ok("+value+")"
        code=code[:match.end()]+f'\nif std::env::var("OMIT").as_deref()==Ok("{entry}") {{return {value};}}\n'+code[match.end():]
    (work/"adapter.rs").write_text(code)
    run(["rustc","--test","--edition=2021","probe.rs",*flags,"-Lnative=.","-lstatic=symbols"])
    cmd=["./probe","--test-threads=1"]
    log=run(cmd)
    passed=int(re.search(r"(\d+) passed",log).group(1))
    for entry in entries:
        proc=subprocess.run(cmd,cwd=work,env=dict(os.environ,OMIT=entry),stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        if proc.returncode==0 or "test result: FAILED" not in proc.stdout:
            raise RuntimeError("bypass "+entry+"\n"+proc.stdout[-800:])
    print(passed,"standalone adapter checks,",len(entries),"bypasses rejected",flush=True)
    return dict(passed=passed,rejected=entries)

def seeds(work,laser,tests,run):
    changes={
        "missing v0 prefix":('if not at_symbols_starts(s:, word: b"__R"): return 0', 'if s.len==0: return 0'),
        "full byte arena":("if not buf.push(s[i]): return false", "if not buf.push(s[i]): return true"),
        "Unicode range start":(r"\x00\x03\x00\x70\x03\x00",r"\x02\x03\x00\x70\x03\x00"),
        "legacy prefix":('word: b"__ZN"', 'word: b"__YX"'),
        "base62 final increment":("if v==0xffffffffffffffff: break", "if v==0xffffffffffffffff: return 0"),
        "argument role":("if part==1 and code!=1","if part==1 and code==1"),
        "suffix":("symbol[end]!=36","symbol[end]!=37"),
        "constant":("if c==112: continue","if c==113: continue"),
        "generated paths":('b"build-source-paths"', 'b"build-source-path"'),
        "missing object":('b"link map names no object file for "','b"no object "'),
        "live count":("if live>total:", "if live>=total:"),
        "raw span":("as_u64(start+pos)","as_u64(start+pos+1)"),
        "debug quoting":("if x==9: c=116","if x==9: c=117"),
        "resource":('word: b"resource:"','word: b"resourceX"'),
        "swift":('word: b"swift:"','word: b"swiftX"'),
        "recorded tail":("while reader.pos<recorded.len:", "while reader.pos>recorded.len:"),
        "duplicate keys":("if base_compare(a: previous,b: name)>=0:", "if base_compare(a: previous,b: name)>0:"),
        "reversed keys":("if base_compare(a: previous,b: name)>=0:", "if base_compare(a: previous,b: name)==0:"),
        "ceiling":("known and now<=ceiling","known and now<ceiling"),
        "forbidden hash":("end-dash!=17","end-dash!=16"),
        "sentinel":("r.owned+=1","r.owned+=2"),
        "unread":("unread.count+=1","unread.count+=2"),
        "scope":('b"object of copied-engine:"','b"object of engine:"'),
        "table":('name: b"total",own:', 'name: b"sum",own:'),
        "product path":('s: b"link.map"', 's: b"link.txt"'),
        "resource walk":('s: b"resource:"', 's: b"res:"'),
        "completion identity":("!=job.generation: return false","==job.generation: return false"),
        "publication":("if dst.len<buf.len:", "if dst.len<=buf.len:"),
    }
    changes["M5 identifier boundary"]=("if p<s.len and (s[p]&192)==128: return bad", "")
    changes["M7 scalar padding"]=("if (name[i]&192)!=128: width+=1", "width+=1")
    # Each accumulator must independently survive the release wrap boundary.
    sums={
        "M6 live bytes": "live=live+%f.size.value",
        "group bytes": "n=n+%old.entry.bytes",
        "bundle total": "totals.bundle=totals.bundle+%value",
        "executable total": "totals.executable=totals.executable+%value",
        "executable bytes": "n=n+%reader.value",
        "unread bytes": "unread.bytes=unread.bytes+%size",
        "owned bytes": "r.owned=r.owned+%size",
        "inlined bytes": "r.inlined=r.inlined+%size",
        "named bytes": "r.named=r.named+%size",
        "owned column": "a=a+%own",
        "inlined column": "b=b+%over",
        "named column": "c=c+%named",
    }
    for label,statement in sums.items():
        changes["wrap "+label]=(statement,statement.replace("+%","+"))
    source=(work/"replay.lsrk").read_text()
    for label,(old,new) in changes.items():
        assert old in source,label
        (work/"fault.lsrk").write_text(source.replace(old,new,1))
        run([laser,"build","fault.lsrk","--release","--lean","--target=wasm32","-o","fault.wasm"])
        result=subprocess.run(["node",str(Path("oracle/wasm.js").resolve()),str(tests),"fault.wasm"],cwd=work,
                              stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=15)
        if not result.returncode or "Error: laser_test_" not in result.stdout:
            raise RuntimeError(label+"\n"+result.stdout[-500:])
    print(len(changes),"directed mutations rejected",flush=True)
    return list(changes)
