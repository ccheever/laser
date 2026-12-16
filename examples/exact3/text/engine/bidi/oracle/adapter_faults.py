"""Exercise real adapter failures in a separate, dispatchable test build."""
from pathlib import Path
import json, os, re, shutil
from run import run, scratch

folder=Path(__file__).resolve().parent

def replay_wrapper(key,signature,body,change):
    # In a separate process, replace the selected result with a script of
    # Rust values captured from this exact test without corruption. Keep
    # the K call and side effects. Only the returned scalar and the output
    # slot targeted by the fault need a script. These are test doubles,
    # never an oracle for correctness.
    ret=signature.split(" -> ")[1].split(" {")[0]
    kind=ret.split("<")[1].split(",")[0]
    cast="saved!=0" if kind=="bool" else "saved as "+kind
    slot=re.search(r"arg_\w+",change)
    read,write="0u64",""
    if slot:
        arg=slot[0]
        read=f"{arg}.first().copied().unwrap_or(0) as u64"
        write=f"if let Some(dst)={arg}.first_mut() {{ *dst=output as _; }}"
    return f"""
        let result=(|| -> {ret} {{{body}
        }})();
        if probe=="record:{key}" {{
            let answer=result?;
            eprintln!("TE_RETURN {{}} {{}}",answer as u64,{read});
            return Ok(answer);
        }}
        if probe=="wrong:{key}" && std::env::var_os("TE_REPLAY").is_some() {{
            let received=result?;
            static SCRIPT: std::sync::OnceLock<std::sync::Mutex<std::vec::IntoIter<u64>>>=std::sync::OnceLock::new();
            let mut script=SCRIPT.get_or_init(|| {{
                let file=std::fs::read_to_string(std::env::var_os("TE_REPLAY").unwrap()).unwrap();
                let values:Vec<u64>=file.split_whitespace().map(|s|s.parse().unwrap()).collect();
                std::sync::Mutex::new(values.into_iter())
            }}).lock().unwrap();
            let saved=script.next().unwrap();
            let output=script.next().unwrap();
            if saved!=received as u64 || output!=({read}) {{ eprintln!("TE_DISCARDED {key}"); }}
            {write}
            if script.len()==0 {{eprintln!("TE_END {key}");}}
            return Ok({cast});
        }}
        result"""

def check():
    root=scratch/"negative"
    if root.exists(): shutil.rmtree(root)
    root.mkdir()
    dest=root/"work"
    shutil.copytree(scratch/"integrated",dest)
    src=dest/"text/engine/src"
    # The stock suites use for_flow and tailored, so call the direct API too.
    with (src/"lib.rs").open("a") as f:
        f.write("\n"+(folder/"answers.rs").read_text())
    # Deliberately bypass two *successful* calls in the scratch adapter.
    # The first uses stock Paragraph::level. The second computes the
    # identity byte mapping of the plain ASCII test fixture in Rust.
    def bypass(file,expression,replacement):
        path=src/file
        original=path.read_text()
        assert original.count(expression)==1
        path.write_text(original.replace(expression,replacement))
    bypass("bidi.rs","(level != 255).then_some(level)", """
        if std::env::var_os("TE_DISCARD").is_some() {
            if self.levels.is_empty(){Some(self.base)}else{self.levels.get(i).copied().flatten()}
        }else{(level != 255).then_some(level)}""")
    bypass("linebreak/css.rs","job.original(0,i as u64).unwrap() as usize","""{
        let mapped=job.original(0,i as u64).unwrap() as usize;
        if std::env::var_os("TE_DISCARD").is_some(){i}else{mapped}
    }""")
    # Supply wrong, successfully returned values as well as refusals.
    corrupt={
        "te_controls":"return Ok(0);", "te_checkpoint_compatible":"return Ok(false);",
        "te_bidi_compact":"return Ok(0);", "te_bidi_level":"return Ok(1);",
        "te_direction_summary":"arg_dst[0]^=1;", "te_direction_read":"arg_dst[0]^=1<<16;",
        "te_direction_copy_line":"arg_indices[0]^=1;", "te_direction_checkpoint":"arg_dst[0]+=1;",
        "te_css_read":"arg_output[0]+=1;", "te_css_config":"return Ok(1);",
        "te_css_breaks":"return Ok(-1);"
    }
    direct=set(corrupt)
    for suffix in "charge cluster begin inject reply seal sync text".split():
        corrupt["te_css_"+suffix]="return Ok(false);"
    for suffix in "line_begin start policy".split():
        corrupt["te_direction_"+suffix]="return Ok(false);"
    for suffix in "word poll add language stream".split():
        corrupt["te_css_"+suffix]="return Ok(-1);"
    corrupt.update({
        "tt_bidi_class":"return Ok(0);", "tt_bidi_bracket":"return Ok(0);",
        "te_direction_index":"return Ok(0);", "te_direction_ordered":"return Ok(0);",
        "te_direction_poll":"return Ok(-3);", "te_direction_step":"return Ok(4);",
        "te_direction_reads":"return Ok(0);", "te_direction_steps":"value^=1;",
        "te_css_steps":"value^=1;", "te_css_count":"return Ok(0);",
        "te_css_visits":"return Ok(0);", "te_css_reads":"return Ok(0);",
        "te_css_original":"value+=1;", "te_css_restore":"return Ok(-1);",
        "te_css_projection":"arg_meta[0]=0;", "te_css_segment":"if let Some(b)=arg_offsets.first_mut(){*b^=1;}",
    })
    # Cover accounting, projection and language callbacks in the same
    # adapter that the Rust suites use. Check the public results in Rust.
    with (src/"linebreak/css.rs").open("a") as f:
        f.write((folder/"consume.rs").read_text())
    adapters="\n".join((src/file).read_text() for file in ("bidi.rs","linebreak/css.rs"))
    funcs=set(re.findall(r"engine_k::(\w+)\(",adapters))
    manifest=set((folder/"native.txt").read_text().split())|funcs
    entries=set()
    for name,path,lib in [("engine","native","engine_k"),("te_direction","te_direction","te_direction"),("te_css","te_css","te_css")]:
        owner=name!="engine"
        text=(scratch/path/(name+".rs")).read_text()
        error="Error::Refused" if owner else "LaserError::ContractViolation"
        pattern=(r"(?m)^    pub fn r#(\w+)\(.*?\{\n" if owner else r"(?m)^pub fn (\w+)\(.*?\{\n")
        def fault(m):
            key=name+"_"+m[1] if owner else m[1]
            if key not in manifest and not owner: return m[0]
            assert key not in entries
            entries.add(key)
            # The same binary can skip one call, or replace its successful
            # return with a refusal. The adapter must observe that Result.
            return m[0]+f"""
        static PROBE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
        let probe=PROBE.get_or_init(||{{
            if let Ok(dir)=std::env::var("TE_TRACE"){{
                std::fs::write(std::path::Path::new(&dir).join("{key}"), std::thread::current().name().unwrap()).unwrap();
            }}
            std::env::var("TE_FAULT").unwrap_or_default()
        }});
        if probe=="skip:{key}" {{eprintln!("TE_FAULT {{probe}}");return Err({error});}}
"""
        text=re.sub(pattern,fault,text)
        for key in sorted(entries):
            name_in_binding="r#"+key[len(name)+1:] if owner else key
            marker="pub fn "+name_in_binding+"("
            if marker not in text: continue
            p=text.index(marker)
            if 'let probe=' not in text[p:text.index('\n    }' if owner else '\n}',p)]: continue
            sign='status(' if owner else 'LaserError::from_status('
            pos=text.index(')?;',text.index(sign,p))+3
            text=text[:pos]+f'\n        if probe=="replace:{key}" {{eprintln!("TE_FAULT {{probe}}");return Err({error});}}'+text[pos:]
            if key in corrupt:
                text=text[:pos]+f'\n        if probe=="wrong:{key}" {{eprintln!("TE_FAULT {{probe}}");{corrupt[key]}}}'+text[pos:]
                start=text.index("\n",p)+1
                stop=text.index("\n    }" if owner else "\n}",start)
                inner=text.index('\n',text.index('if probe=="skip:',start))
                wrapper=replay_wrapper(key,text[p:start],text[inner:stop],corrupt[key])
                text=text[:inner]+wrapper+text[stop:]
        path=root/(lib+".rs")
        path.write_text(text)
        run("rustc","--crate-type=rlib","--crate-name",lib,"--edition=2021","-O","-L","native=.",
            "-l","static="+name,path,"-o",root/("lib"+lib+".rlib"))
    assert entries==set(corrupt),entries^set(corrupt)
    assert entries==manifest,entries^manifest
    flags=f"--extern engine_k={root}/libengine_k.rlib -L native={scratch} -L dependency={root}"
    env=dict(os.environ,TMPDIR=str(root),RUSTFLAGS=flags,RUSTDOCFLAGS=flags)
    log=run("cargo","test","--locked","--offline","--no-run","--message-format=json-render-diagnostics","-p","exact-text",cwd=dest,env=env)
    tests={}
    unit=None
    for line in log.splitlines():
        if not line.startswith("{"): continue
        item=json.loads(line)
        if item.get("reason")!="compiler-artifact" or not item.get("executable") or not item["profile"]["test"]:continue
        binary=item["executable"]
        if item["target"]["name"]=="exact_text": unit=binary
        trace=root/item["target"]["name"]
        trace.mkdir()
        run(binary,"--test-threads=1",cwd=dest/"text/engine",env=dict(env,TE_TRACE=str(trace)))
        for event in trace.iterdir():
            tests.setdefault(event.name,(binary,event.read_text()))
    assert entries==tests.keys(),entries^tests.keys()
    def detected(proc,seed):
        return (proc.returncode!=0 and "TE_FAULT "+seed in proc.stdout
                and "test result: FAILED" in proc.stdout)
    results={}
    discarded=[]
    replayed=[]
    assert unit
    for action in ["skip","replace","wrong"]:
        refused=[]
        for key in sorted(entries):
            binary,test=tests[key]
            if action=="wrong":
                if key in direct or key in {"te_css_count","te_direction_ordered","te_css_poll"}: binary,test=unit,"te_direct_breaks"
                if key in {"te_css_original","te_css_steps","te_direction_steps","te_direction_index","te_css_segment","te_css_projection","te_css_word"}:
                    binary,test=unit,"linebreak::css::te_consume"
                if key=="te_direction_reads":
                    binary,test=unit,"bidi::tests::a_removed_characters_level_is_sought_a_cell_a_step"
            seed=action+":"+key
            proc=run(binary,"--exact",test,"--nocapture",cwd=dest/"text/engine",
                     env=dict(env,TE_FAULT=seed),probe=True)
            from run import commands
            commands[-1]="TE_FAULT="+seed+" "+commands[-1]
            assert detected(proc,seed),(seed,test,proc.stdout[-900:])
            if action=="wrong":
                clean=run(binary,"--exact",test,"--nocapture",cwd=dest/"text/engine",
                          env=dict(env,TE_FAULT="record:"+key))
                commands[-1]="TE_FAULT=record:"+key+" "+commands[-1]
                rows=re.findall(r"TE_RETURN (\d+ \d+)",clean)
                assert rows and "1 passed" in clean,key
                script=root/(key+".returns")
                script.write_text("\n".join(rows)+"\n")
                fake=run(binary,"--exact",test,"--nocapture",cwd=dest/"text/engine",
                         env=dict(env,TE_FAULT=seed,TE_REPLAY=str(script)),probe=True)
                commands[-1]=f"TE_REPLAY=$TMPDIR/negative/{script.name} TE_FAULT={seed} "+commands[-1]
                assert fake.returncode==0 and "1 passed" in fake.stdout,(key,fake.stdout[-500:])
                assert "TE_DISCARDED "+key in fake.stdout and "TE_END "+key in fake.stdout,key
                assert "TE_FAULT "+seed in fake.stdout and not detected(fake,seed)
                replayed.append(key)
            if action=="wrong" and key in {"te_bidi_level","te_css_original"}:
                shadow=run(binary,"--exact",test,"--nocapture",cwd=dest/"text/engine",
                           env=dict(env,TE_FAULT=seed,TE_DISCARD="1"),probe=True)
                commands[-1]="TE_DISCARD=1 TE_FAULT="+seed+" "+commands[-1]
                # Returning Rust's correct answer makes the seeded wrong
                # answer invisible. The same acceptance check must reject it.
                assert shadow.returncode==0 and "TE_FAULT "+seed in shadow.stdout
                assert "1 passed" in shadow.stdout and not detected(shadow,seed)
                discarded.append(key)
            refused.append(key)
        results[action]=refused
        print(action,len(refused),"refused",flush=True)
    results["scripted_substitution_refused"]=replayed
    results["rust_substitution_refused"]=discarded
    return results

if __name__=="__main__": check()
