"""R9. Generate typed fault and correct-answer controls from the adapter call sites.
Build the alternatives together, then select exactly one per isolated process.
Keeping the alternatives outside the production adapter avoids test switches there.
"""
import os,re,subprocess,shutil
from pathlib import Path as P

# (perturbation after K, independent Rust replacement after that perturbation).
# The first variant must change the observed answer. The second must match Rust
# and thus fail the same sensitivity check, even though both entered K.
controls={
 "gws_resume":("0u32","match completed {0=>3,1=>4,_=>if !failed{0}else if poisoned{2}else{1}}"),
 "gwn_take":("0u32","match step {0=>3,1=>4,_=>status}"),
 "gwn_admit":("true","s.world().is_some()"),
 "gwn_count":("v^1","x.counts.get(i as usize).copied().unwrap_or(u64::MAX)"),
 "gwn_ledger":("v^1","u64::from(5*x.ledger.keys().len() as u32)"),
 "gwn_abi_len":("v^1","x.output.len() as u32"),
 "gwn_hold":("0u32","1u32"),"gwn_rewind":("0u32","2u32"),"gwn_confirm":("0u32","3u32"),
 "gaw_held":("!v","held!=0"),"gaw_pause":("v^1","bits"),
 "gaw_resize":("{p.input[old as usize..].fill(165);v}","{p.input[old as usize..].fill(0);len}"),
 "gaw_volume":("v^1","u32::from(failed)"),
 "$choice":("0u32","if cfg!(plain){2u32}else{1u32}"),
 "gaw_ledger":("v^1","u64::from(5*p.ledger.keys().len() as u32)"),
 "gaw_abi_len":("v^1","p.receipt.bytes.len() as u32"),
 "gaw_count":("v^1","p.all().get(which as usize).copied().unwrap_or(u64::MAX)"),
 "painter_steps":("v+1","steps::law(rows).submissions"),
 "gas_game":("{v.digest=!v.digest;v}","{let g=GAMES.get(i as usize);ffi::GasGame{factory:g.map_or(0,|g|g.hosted),digest:g.is_some_and(|g|g.bundle_sha256.is_some()),assets:g.is_some_and(|g|g.hosted_with_assets.is_some())}}"),
 "gas_name":("0u32","{let s=GAMES[i as usize].name.as_bytes();name[..s.len()].copy_from_slice(s);s.len() as u32}"),
 "gnp_diff":("{v.valid=!v.valid;v}","rust_diff(a,b,w,h)"),
 "gnp_fault":("v^1","event(site,during,limit,losses,attach,shown,interleaved)"),
 "gn_vulkan_due":("v^1","result"),
 "gwf_setup":("{v.bodies=if v.bodies==0 {1}else{0};v}","k::GwfArgs{bodies:args.bodies,rest:args.rest,panic_at:args.panic_at}"),
 "gwf_tick_mode":("0u32","if args.panic_at==u32::MAX as u64 {1} else if args.panic_at!=0 && w.tick().0+1==args.panic_at {2} else {0}"),
 "gwf_identity":("v^1","IDENTITY.logic"),
 "gwf_panic":("v-1",'{let s=format!("fixture panic at tick {}",args.panic_at);msg[..s.len()].copy_from_slice(s.as_bytes());s.len() as u32}'),
 "gwf_inspect":("v-1",r'{let s=format!("{{\"x\":{},\"pointer\":{:?}}}",f32::from_bits(x.unwrap_or_default()),[a,b]);dst[..s.len()].copy_from_slice(s.as_bytes());s.len() as u32}'),
 "gwf_insert":("{v.refused=1;v}","{let found=self.rows.iter().position(|(id,_)|id==&key).map_or(0,|i|i as u32+1);let new=u32::from(found==0);k::GwfIndex{count:self.index.count+new,used:self.index.used+new*key.len() as u32,found,refused:0}}"),
 "gwf_compact":("!v","true"),
 "gwf_schema":("v^1","exact_game_drift::SEED")
}
pattern=re.compile(r'(?:\$crate::)?(?:k::|ffi::)(\$choice|\w+)\(|\b(gws_resume)\(')

def generate(source):
    ids=[]
    if "gaw_volume" in source:
        source=source.replace('k::gaw_volume(p.set_master_volume(level).is_err()).unwrap();',
                              '{let failed=p.set_master_volume(level).is_err();k::gaw_volume(failed).unwrap()};')
    if "match gws_resume(" in source:
        # Observe the final answer separately. A fault on request zero
        # cannot distinguish a Rust return after both effects ran.
        source=source.replace("session.done(done)", """{
            let answer=session.done(done);
            if std::env::var("TINY_SITE").as_deref()==Ok("gws_status")
                && std::env::var_os("TINY_RESTORE").is_some() { return answer; }
            answer
        }""")
    def inject(m):
        name=m[1] or m[2]
        fault,rust=controls[name]
        if name=="gwf_identity" and "true" in m[0]:rust="IDENTITY.content"
        if name=="gaw_resize":
            fault=fault.replace("[old as usize..]","[old.min(len) as usize..]")
            rust=rust.replace("[old as usize..]","[old.min(len) as usize..]")
        site=name.strip("$")+"_"+str(len(ids))
        ids.append(site)
        return ('{let mut v='+m[0]+'; if std::env::var("TINY_SITE").as_deref()==Ok("'+site+'") {'
                'let changed={'+fault+'}; if std::env::var_os("TINY_RESTORE").is_some(){'+rust+'}else{changed}}else{v}}')
    expr=re.compile('(?:'+pattern.pattern+')'+r'.*?\)\.unwrap\(\)')
    out=expr.sub(inject,source)
    assert ids and len(ids)==len(pattern.findall(source)),ids
    if "gws_resume_0" in ids:
        ids.append("gws_status")
        # The final status has no effects. Rotate only legal status codes.
        out=re.sub(r"(let mut v=gws_resume\(.*?\)\.unwrap\(\);)",r"""\1
            if completed==2 && std::env::var("TINY_SITE").as_deref()==Ok("gws_status"){
                v=(v+1)%3;
            }""",out)
    return out,ids

def audit(g):
    w=g["work"]/"controls"
    w.mkdir(exist_ok=True)
    source=P("oracle/adapter")
    env=g["env"]
    c=g["c"]
    name=c.name
    env["TINY_ABI"]=str(g["work"]/"abi"/(name+".rs"))
    env["CARGO_MANIFEST_DIR"]=str(g["root"]/g["rel"])
    if hasattr(c,"prepare_source"): c.prepare_source(g["root"],g["work"],env)
    libs=g["deps"]() if c.packages else {}
    if hasattr(c,"reference"): c.reference(g,libs)
    verified=[]
    def compare(exe,ids,stock=None):
        def result(site="",restore=False):
            args=os.environ.copy()
            args["TINY_SITE"]=site
            if restore:args["TINY_RESTORE"]="1"
            proc=subprocess.run([exe],capture_output=True,env=args,timeout=180)
            g["evidence"]["commands"].append([g["clean"](f"TINY_SITE={site} "+("TINY_RESTORE=1 " if restore else "")+str(exe)),proc.returncode])
            return proc.returncode,proc.stdout
        ok=result()
        assert ok[0]==0 and (stock is None or ok[1]==stock),("control",exe,ok[0])
        for site in ids:
            print("verify",site,flush=True)
            changed=result(site)
            assert changed!=ok,("K answer unused",site)
            assert result(site,True)==ok,("incorrect Rust substitution",site)
            verified.append(exe.name+"/"+site)
    def make(file,extra=""):
        text,ids=generate((source/file).read_text())
        p=w/file
        p.write_text(extra+text.replace('include!("../','include!("'))
        return p,ids
    if name=="pictures":
        shutil.copyfile("oracle/schedule.rs",w/"schedule.rs")
        p,ids=make("probe.rs",P("oracle/rust_diff.rs").read_text())
        g["rustc"](p,w/"probe",link=True)
        compare(w/"probe",ids,g["recorded"]().encode())
        p,ids=make("renew.rs")
        env["TINY_RENEW"]=str(g["work"]/"renewal.rs")
        g["rustc"](p,w/"renew",link=True)
        compare(w/"renew",ids)
    elif name=="surface":
        shutil.copyfile("oracle/registry.rs",w/"registry.rs")
        p,ids=make("table.rs",P("oracle/harvest.rs").read_text().split('include!("registry.rs")')[0])
        g["rustc"](p,w/"table",link=True)
        compare(w/"table",ids,g["recorded"]().encode())
    else:
        p,ids=make("lib.rs")
        pkg=g["package"].replace("-","_")
        libs.pop(pkg,None)
        out=w/("lib"+pkg+".rlib")
        g["rustc"](p,out,libs,["--crate-type=rlib","--crate-name",pkg],True)
        libs[pkg]=out
        for i,flags in enumerate(getattr(c,"variants",[[]])):
            exe=w/("oracle"+str(i))
            g["rustc"]("oracle/harvest.rs",exe,libs,flags)
            compare(exe,ids,P("oracle/"+("plain" if i else "vectors")+".lsrk").read_bytes())
        if name=="fixture":
            p,ids=make("schema.rs")
            shutil.copyfile(source/"page.rs",w/"page.rs")
            names=(source/"names.rs").read_text()
            call=re.search(r"k::gwf_insert[^;]+;",names)[0]
            control,more=generate(call)
            (w/"names.rs").write_text(names.replace(call,control))
            g["rustc"](p,w/"page",libs)
            compare(w/"page",ids[:1]+more,g["run"](g["work"]/"stock").encode())
            # Drift currently has no single scoped map. Also observe the
            # request at render_page, where the policy is distinguishable.
            interface="""use exact_game_web_fixture::{Args,Drift,k};
use exact_game_core::Data;
fn render_page<G>(seed:u64,_:exact_game_core::data::Shape,compact:bool)->Result<String,String>{
    Ok(format!("{seed} {compact}"))
}
"""
            original=g["root"]/"game/web/fixture/examples/schema/body.rs"
            for tag,text in [("reference",original.read_text()),("request",p.read_text())]:
                control=w/(tag+".rs")
                control.write_text(interface+text[text.index("fn main()"):].split("#[cfg(test)]")[0])
                g["rustc"](control,w/tag,libs)
            compare(w/"request",ids[1:],g["run"](w/"reference").encode())
    assert verified==P("oracle/entries.txt").read_text().splitlines(),verified
    g["counts"]["adapter_entries"]=len(verified)
    g["counts"]["correct_answer_bypasses_refused"]=len(verified)
    g["evidence"]["controlled_sites"]=verified
    print("R9",verified,flush=True)
    if g["mode"] == "check":
        import results
        results.verify(g)
