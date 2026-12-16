"""Select an omitted or replaced generated call only in the probe build."""
import json
from pathlib import Path
from .original import controls
import re
import subprocess


def faultable(text):
    symbols=[]
    def wrap(m):
        signature,name,ty,body=m.groups()
        if name=="ses_host_reply":
            return m[0]  # internal to the K continuation
        symbols.append(name)
        if ty=="SesHostOffer":
            changed="{ out_ret.request.op=99; out_ret }"
        elif ty=="SesHostLink":
            changed="{ out_ret.inverse=u64::MAX; out_ret }"
        elif ty=="bool":
            changed="!out_ret"
        elif ty=="i64":
            changed="-99"
        else:
            changed="99"
        return (signature+'\n    if std::env::var("SES_SKIP").as_deref()==Ok("'+name+'") { return Err(LaserError::ContractViolation); }'
            +body+'    if std::env::var_os("SES_TRACE").is_some() { eprintln!("K_RETURN '+name+'"); }\n'
            +'    if std::env::var("SES_REPLACE").as_deref()==Ok("'+name+'") { return Ok('+changed+'); }\n    Ok(out_ret)\n}')
    pattern=r'(pub fn (ses_host_\w+)\([^\n]+\) -> Result<(\w+), LaserError> \{)(.*?\n)    Ok\(out_ret\)\n\}'
    result=re.sub(pattern,wrap,text,flags=re.S)
    assert symbols and len(symbols)==text.count("pub fn ses_host_")-1
    return result,symbols


def fault_checks(tree,dest,run):
    from measure import with_probes
    binding=tree/"session/ses_bindings/lib.rs"
    original=binding.read_text()
    source,names=faultable(original)
    checks=[]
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
            filters=["hosts::style::tests::","hosts::undo::tests::"]
            listing=run(binary,*filters,"--list",cwd=root,env=env)
            for test in re.findall(r"^(hosts::(?:style|undo)::tests::\w+): test$",listing,re.M):
                p=subprocess.run([binary,"--exact",test,"--nocapture"],cwd=root,
                    env={**env,"SES_TRACE":"1"},text=True,capture_output=True)
                assert p.returncode==0,p.stdout+p.stderr
                if "1 ignored" in p.stdout:
                    continue
                assert "1 passed;" in p.stdout,p.stdout
                trace[test]=sorted(set(re.findall(r"K_RETURN (ses_host_\w+)",p.stderr)))
            assert len(trace)==16,trace
            assert sum(bool(v) for k,v in trace.items() if k.startswith("hosts::style::"))==14,trace
            def exercise(case,settings):
                for file in ("style","undo"):
                    (dest/(file+".json")).unlink(missing_ok=True)
                cmd=[binary,case,"--nocapture","--test-threads=1"]
                p=subprocess.run(cmd,cwd=root,env={**env,"SES_TRACE":"1",**settings},
                                 capture_output=True,text=True)
                called=re.findall(r"K_RETURN (ses_host_\w+)",p.stderr)
                if p.returncode:
                    assert p.returncode==101 and "1 failed;" in p.stdout,p.stderr[-800:]
                    return False,called
                assert "1 passed;" in p.stdout,p.stdout[-800:]
                if case.startswith("measure"):
                    file=case.removeprefix("measure_host_")+".json"
                    return json.loads((dest/file).read_text())==json.loads(Path("oracle",file).read_text()),called
                return True,called

            positive={}
            for name in names:
                case="measure_host_undo"
                if name in ("ses_host_select","ses_host_read"):
                    case="measure_host_style"
                if name=="ses_host_argument":
                    case="style::tests::two_held_argument_edits"
                if case not in positive:
                    correct,positive[case]=exercise(case,{})
                    assert correct,case
                assert name in positive[case],(name,case)
                for key in ("SES_SKIP","SES_REPLACE","SES_ORIGINAL"):
                    same,called=exercise(case,{key:name})
                    if key=="SES_ORIGINAL":
                        # Stock must still answer correctly. Reject it because
                        # this binding no longer appears in the call trace.
                        assert same,(key,name,case)
                        refused=name not in called
                    else:
                        refused=not same
                    checks.append([key,name,case,refused])
                    if not refused:
                        print("survived",checks[-1],flush=True)
    finally:
        binding.write_text(original)
    return checks,trace,bodies
