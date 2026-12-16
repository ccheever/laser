"""Probe every adapter-to-K entry with a successful, observable result change."""
from pathlib import Path
import os
import re


# Use valid alternatives. A trap, panic or timeout cannot pass a challenge.
AFTER = {
    "dispatch":"if arg_run==1 {arg_dst[3]=90;}",
    "gv_workers_step":"if op==15 {out_ret+=1;}",
    "gv_join_step":"if event==4 {out_ret=7;}",
    "gv_cache_room":"out_ret^=1;",
    "gv_cache_warm":"out_ret^=1;",
    "gv_cache_length":"out_ret=2;",
    "gv_cache_open":"out_ret=3;",
    "gv_cache_seal":"dst[0]^=1;",
    "gv_cache_message":"dst[0]^=1;",
    "gv_cache_read":"if event==1 {out_ret=8;}",
    "gv_launch_step":"if op==10 {out_ret=-4;}",
    "gv_launch_register":"if out_ret==9 {out_ret=0; q[3]=0;}",
    "gv_warming_words":"dst[0]^=1;",
    "gv_warming_job":"dst[25]+=1;",
    "gv_pipeline_step":"if event==0 {out_ret=2;}",
    "flags":"answer^=2;", "claim":"answer+=1;",
    "finish":"arg_receipt[1]=(-4i32) as u32 as u64;",
    "count":"answer=0;",
    "read":"arg_dst[5]^=1;",
    "lost":"answer^=1;",
    "current":"answer+=1;",
    "turn":"if arg_tag==1 {answer=1;}",
    "waiting":"answer=false;",
    "wait_ms":"answer+=1;",
    "millis":"answer+=1.0;",
    "injection":"answer=0;",
}
# These effects publish state. Change a single input to that K transition.
BEFORE = {
    "schedule":("handles","&alternate"), "reply":("code","-4"), "batch":("uncached","0"), "deal":("nth","2"), "observe":("warm","0"),
    "signal":("batch","0"), "meet":("count","0"), "begin":("warm","1"),
}


def inventory():
    groups = {}
    methods = set(re.findall(r"^\s+fn (\w+)\(",Path("owner/compiler_owner.lsrk").read_text(),re.M))
    for file in sorted(Path("oracle/adapter").glob("*")):
        group = {"kept":"threads","thread_join":"threads","warm":"launch",
                 "cache":"cache","pipelines":"pipeline"}[file.stem]
        source=file.read_text()
        names=set(re.findall(r"\bgv_\w+",source))
        if file.stem=="warm":
            names.update(re.findall(r"\brows\.(\w+)\(",source))
        if file.stem=="pipelines":
            names.update(re.findall(r"\.rows\s*\.0\s*\.(\w+)\(",source))

        for name in sorted(names):
            assert name not in groups
            groups[name]=group
    assert set(groups)&methods==methods-{"nanos"}
    assert set(groups)==AFTER.keys()|BEFORE.keys(),set(groups)^(AFTER.keys()|BEFORE.keys())
    return groups


def instrument(s,binding):
    groups=inventory()
    names=list(groups)
    seen=set()
    def arm(name):
        assert name not in seen
        seen.add(name)
        return 'static CHANGE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();\n'+(
            f'let change=*CHANGE.get_or_init(|| std::env::var("GV_CHANGE").as_deref()==Ok("{name}"));')
    def returned(name):
        return f'crate::observed({names.index(name)}, "{name}");\n'
    def portable(m):
        name=m[1]
        return m[0]+'\n'+arm(name)+'\n'+returned(name)+'if change {'+AFTER[name]+'}'
    def method(m):
        sig,name,kind,body=m.groups()
        if name not in groups:
            return m[0]
        code=sig+'\n'+arm(name)+'\n'
        if name=="schedule":
            code+="let alternate=[arg_handles[0],arg_handles[1],arg_handles[2],91u64];\n"
        if name in BEFORE:
            arg,value=BEFORE[name]
            code+=f'let arg_{arg}=if change {{{value}}} else {{arg_{arg}}};\n'
        code+=f'let answer=(|| -> Result<{kind},Error> {{'+body+'})();\n'
        code+='let mut answer=answer?;\n'+returned(name)
        if name in AFTER:
            code+='if change {'+AFTER[name]+'}\n'
        return code+'Ok(answer)\n    }'
    binding=re.sub(r"(?ms)^pub fn (gv_\w+)\([^\n]+\{.*?LaserError::from_status\(st\)\?;",portable,binding)
    owner=(s/"ownerabi/gvcompiler.rs").read_text()
    owner=re.sub(r"(?ms)^(    pub fn r#(\w+)\([^\n]+ -> Result<(\w+), Error> \{)(.*?)^    }",method,owner)
    assert seen==set(names) and len(names)<=64,seen^set(names)
    (s/"ownerabi/observed.rs").write_text(owner)
    observed=Path("../oracle/adapter/observe.in").read_text().replace("u16","u64")
    return observed+binding+'\n#[path="ownerabi/observed.rs"] pub mod compiler;\n'


STOCK = """
#[cfg(test)]
impl Made {
    pub(super) fn take_for_test(self)->u64 {
        use ::ash::vk::Handle;
        self.raw.as_raw()
    }
}
#[cfg(test)]
impl Compiler {
    pub(super) fn first_returned(&self)->bool { self.first.load(Ordering::Acquire) }
    pub(super) fn hold(&self)->(bool,u64) {
        (self.calls.meet.0.load(Ordering::Relaxed)>0,self.calls.meet.1.load(Ordering::Relaxed))
    }
}
"""
ADAPTER = """
#[cfg(test)]
impl Made {
    pub(super) fn take_for_test(mut self)->u64 {
        self.take(&mut [0;6]).as_raw()
    }
}
#[cfg(test)]
impl Compiler {
    pub(super) fn first_returned(&self)->bool { self.lock().rows.0.turn(0,2,1).unwrap()==1 }
    pub(super) fn hold(&self)->(bool,u64) {
        let mut s=self.lock();
        (s.rows.0.waiting(0,0).unwrap(),s.rows.0.wait_ms(0).unwrap())
    }
}
"""


def drivers(s,run,crate,group):
    binaries=[]
    for side in ("stock","overlay"):
        hot=side=="overlay"
        if group=="threads":
            root=s/side/"src"
            src=(root/"lib.rs").read_text()
        else:
            root=crate/"tests"
            stem={"cache":"gv_cache","launch":"gv_hot" if hot else "gv_cache",
                  "pipeline":"gv_hotpipe" if hot else "gv_pipeline"}[group]
            src=(root/(stem+".rs")).read_text()
            if group=="cache":
                src+="\nuse "+("adapter" if hot else "reference")+" as subject;\n"
            if group=="pipeline":
                # The host trace supplies one actual dealt fault to both bodies.
                src=src.replace("Option<pipelines::Dealt> {\n        None",
                    "Option<pipelines::Dealt> {\n        Some(pipelines::Dealt { fault: Some(vk::Result::ERROR_DEVICE_LOST), ..Default::default() })")
                module="worker_pipelines.rs" if hot else "ffi/pipelines.rs"
                file=crate/"src"/module
                accessor=file.with_name("flow_"+file.name)
                accessor.write_text(file.read_text()+(ADAPTER if hot else STOCK))
                src=src.replace("../src/"+module,"../src/"+str(accessor.relative_to(crate/"src")))
        source=root/f"flow_{side}_{group}.rs"
        source.write_text(src+"\n"+Path(f"oracle/flow_{group}.rs").read_text()+"\n"+Path("oracle/flow.in").read_text())
        binary=s/source.stem
        args=["rustc","--edition=2024","--test",source,"--extern",f"worker_bridge={s}/libworker_bridge.rlib","-o",binary]
        if group!="threads":
            args+=["@"+str(s/"width-libs")]
        if group in ("threads","pipeline"):
            args+=["--cfg",'feature="surface-tests"' if group=="threads" else 'feature="corpus"']
        run(args,source.stem+"-build.log")
        binaries.append(binary)
    return binaries


def verify(s,run,crate):
    groups=inventory()
    results={}
    for group in sorted(set(groups.values())):
        stock,overlay=drivers(s,run,crate,group)
        for name in sorted(k for k in groups if groups[k]==group):
            def probe(mode,gold=""):
                label=f"flow-{name}-{mode}"
                trace=s/(label+".calls")
                trace.unlink(missing_ok=True)
                env=dict(os.environ,GV_ENTRY=name,GV_OBSERVE=str(trace),GV_CONTROL=mode,
                         GV_STOCK=gold,GV_CHANGE=name if mode in ("change","replace") else "")
                binary=stock if mode=="stock" else overlay
                out=run([binary,"--exact","gv_flow","--nocapture"],label+".log",env=env,timeout=20)
                assert "1 passed" in out
                answer,=re.findall(r"GV_ANSWER=(.+)",out)
                marks={l.split("\t")[-1] for l in trace.read_text().splitlines()} if trace.exists() else set()
                return answer, name in marks
            gold,_=probe("stock")
            actual=probe("normal")
            assert actual==(gold,True),(name,gold,actual)
            omitted=probe("skip",gold)
            assert omitted==(gold,False),(name,omitted)
            def consumes(observation):
                answer,called=observation
                return called and answer!=gold
            changed=probe("change")
            assert consumes(changed),(name,gold,changed)
            replaced=probe("replace",gold)
            assert replaced==(gold,True) and not consumes(replaced),(name,replaced)
            results[name]=dict(group=group,completed=actual[1],skip_refused=omitted!=actual,
                               challenge=consumes(changed),replacement_refused=not consumes(replaced))
        print("checked adapter flow",group,len(results),flush=True)
    return dict(entries=len(results),checks=results,
                skips_refused=sum(r["skip_refused"] for r in results.values()),
                replacements_refused=sum(r["replacement_refused"] for r in results.values()))
