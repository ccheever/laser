"""Select an omitted or replaced generated call only in the probe build."""
import json
from collections import Counter
from pathlib import Path
from .original import controls
import re
import subprocess


# ses_host_reply is internal to the K continuation. ses_host_argument is
# hosting's search over shared SesAcceptedEdit rows. Neither is called
# by the two assigned Rust files. The K replay and sweep check both.
UNWRAPPED={"ses_host_reply","ses_host_argument"}


def faultable(text):
    symbols=[]
    def wrap(m):
        signature,name,ty,body=m.groups()
        if name in UNWRAPPED:
            return m[0]
        symbols.append(name)
        if ty=="SesHostEditOffer":
            changed="{ out_ret.request.op=99; out_ret }"
        elif ty=="SesHostWindow":
            changed="{ out_ret.source=99; out_ret }"
        elif ty=="SesHostLink":
            changed="{ out_ret.inverse=u64::MAX; out_ret }"
        elif ty=="bool":
            changed="!out_ret"
        elif ty=="i64":
            changed="-99"
        else:
            changed="99"
        trace=name+('@{}",kind' if name=="ses_host_refusal" else '"')
        return (signature+'\n    if std::env::var("SES_SKIP").as_deref()==Ok("'+name+'") { return Err(LaserError::ContractViolation); }'
            +body+'    if std::env::var_os("SES_TRACE").is_some() { eprintln!("K_RETURN '+trace+'); }\n'
            +'    if std::env::var("SES_REPLACE").as_deref()==Ok("'+name+'") { return Ok('+changed+'); }\n    Ok(out_ret)\n}')
    pattern=r'(pub fn (ses_host_\w+)\([^\n]+\) -> Result<(\w+), LaserError> \{)(.*?\n)    Ok\(out_ret\)\n\}'
    result=re.sub(pattern,wrap,text,flags=re.S)
    assert symbols and len(symbols)==text.count("pub fn ses_host_")-len(UNWRAPPED)
    return result,symbols


def fault_checks(tree,dest,run):
    from measure import with_probes
    binding=tree/"session/ses_bindings/lib.rs"
    original=binding.read_text()
    source,names=faultable(original)
    checks=[]
    calls={}
    def parse(stderr):
        return dict(sorted(Counter(re.findall(r"K_RETURN (ses_host_\w+(?:@\d+)?)",stderr)).items()))
    def returned(counts):
        return sorted({k.split("@")[0] for k in counts})
    try:
        binding.write_text(source)
        with controls(tree,names) as bodies, with_probes(tree,dest) as env:
            from relink import link
            binary=link(tree,dest,run,env)
            if not binary:
                output=run("cargo","test","--offline","--locked","-p","exact-session","--lib",
                       "--no-run","--message-format=json",cwd=tree,env=env)
                binary,=[x["executable"] for x in map(json.loads,output.splitlines()) if x.get("executable")]
            root=tree/"session"
            trace={}
            browser={}
            filters=["hosts::style::tests::","hosts::undo::tests::"]
            listing=run(binary,*filters,"--list",cwd=root,env=env)
            for test in re.findall(r"^(hosts::(?:style|undo)::tests::\w+): test$",listing,re.M):
                p=subprocess.run([binary,"--exact",test,"--nocapture"],cwd=root,
                    env={**env,"SES_TRACE":"1"},text=True,capture_output=True)
                assert p.returncode==0,p.stdout+p.stderr
                if "1 ignored" in p.stdout:
                    # Browser cases run unchanged with --ignored when the
                    # pinned carrier is available. Record their K returns.
                    p=subprocess.run([binary,"--exact",test,"--ignored","--nocapture"],cwd=root,
                        env={**env,"SES_TRACE":"1"},text=True,capture_output=True)
                    ok=p.returncode==0 and "1 passed;" in p.stdout
                    browser[test]=dict(passed=ok,calls=parse(p.stderr))
                    if not ok:
                        browser[test]["output"]=(p.stdout+p.stderr)[-1200:]
                    continue
                assert "1 passed;" in p.stdout,p.stdout
                calls[test]=parse(p.stderr)
                trace[test]=returned(calls[test])
            style=[v for k,v in trace.items() if k.startswith("hosts::style::")]
            assert style and all(style),trace
            def exercise(case,settings):
                for file in ("style","undo"):
                    (dest/(file+".json")).unlink(missing_ok=True)
                cmd=[binary,case,"--nocapture","--test-threads=1"]
                p=subprocess.run(cmd,cwd=root,env={**env,"SES_TRACE":"1",**settings},
                                 capture_output=True,text=True)
                called=parse(p.stderr)
                if p.returncode:
                    assert p.returncode==101 and "1 failed;" in p.stdout,p.stderr[-800:]
                    return False,called
                assert "1 passed;" in p.stdout,p.stdout[-800:]
                if case.startswith("measure"):
                    file=case.removeprefix("measure_host_")+".json"
                    return json.loads((dest/file).read_text())==json.loads(Path("oracle",file).read_text()),called
                return True,called

            # Pin counts by test and refusal kind. A bypass at one call
            # cannot hide behind another call to the same K export.
            plans={}
            for name in names:
                case="measure_host_undo"
                if name in ("ses_host_select","ses_host_read"):
                    case="measure_host_style"
                if name=="ses_host_visit":
                    case="style::tests::two_held_argument_edits"
                pages=name in {"ses_host_hash","ses_host_window","ses_host_scan","ses_host_write"}
                settings={"SES_PAGES":"1"} if pages else {}
                label=case+("_paged" if pages else "")
                plans[name]=(case,label,settings)
                if label not in calls:
                    correct,calls[label]=exercise(case,settings)
                    assert correct,case
                assert name in returned(calls[label]),(name,case)
            (dest/"calls.json").write_text(json.dumps(calls,sort_keys=True,indent=2)+"\n")
            expected=json.loads(Path("oracle/calls.json").read_text())
            assert calls==expected,[(k,v,expected.get(k)) for k,v in calls.items() if v!=expected.get(k)]
            for name,(case,label,settings) in plans.items():
                for key in ("SES_SKIP","SES_REPLACE","SES_ORIGINAL"):
                    same,called=exercise(case,{**settings,key:name})
                    if key=="SES_ORIGINAL":
                        assert same,(key,name,case)
                        refused=called!=expected[label]
                    else:
                        refused=not same
                    checks.append([key,name,label,refused])
                    if not refused:
                        print("survived",checks[-1],flush=True)
            label="measure_host_undo"
            same,called=exercise(label,{"SES_SITE":"undo::source_moved"})
            assert same and "ses_host_refusal" in returned(called)
            assert "ses_host_refusal@4" in expected[label] and "ses_host_refusal@4" not in called
            checks.append(["SES_SITE","undo::source_moved",label,called!=expected[label]])
    finally:
        binding.write_text(original)
    return checks,trace,bodies,browser
