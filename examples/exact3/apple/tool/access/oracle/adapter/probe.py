"""Require a call even when a substituted answer would satisfy the test."""
import json,os,re
from pathlib import Path

def exercise(ctx):
    from adapter.host import isolation
    abi=ctx.work/"abi/apple_tool.rs"
    lib=ctx.tool/"src/lib.rs"
    original=abi.read_text()
    before=lib.read_text()
    traced=original
    # These paths run only in probe executables. Record the exact 27-word
    # lifecycle results on the control so a bypass cannot touch a device.
    entries={
        "at_selection_alerts":"return Ok(true);",
        "at_selection_test_identifiers":"return Ok(true);",
        "at_check_ios_plan":"return Ok(0);",
        "at_simulator_tree":"d[..name.len()].copy_from_slice(name);return Ok(u32::try_from(name.len()).unwrap());",
        "at_simulator_fresh_named":None,
        "at_simulator_delete":None
    }
    for name,shortcut in entries.items():
        path='std::path::Path::new(env!("AT_WORK")).join("'+name+'.job")'
        save=""
        if shortcut is None:
            shortcut='let saved=std::fs::read('+path+').unwrap(); for (i,v) in saved.chunks_exact(8).enumerate(){job[i]=u64::from_le_bytes(v.try_into().unwrap());} return Ok(0);'
            save='if std::env::var_os("ACCESS_CAPTURE").is_some(){std::fs::write('+path+',job.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>()).unwrap();}'
        pos=traced.index("let st = unsafe { laser_"+name+"(")
        end=traced.index("Ok(out_ret)",pos)
        skip='if std::env::var("ACCESS_BYPASS").as_deref()==Ok("'+name+'"){'+shortcut+'}\n'
        traced=traced[:pos]+skip+traced[pos:end]+save+'eprintln!("ACCESS_CALL '+name+'");\n    '+traced[end:]
    try:
        lib.write_text(before+"\n"+Path("oracle/adapter/probe.rs").read_text())
        abi.write_text(traced)
        log,_=ctx.run("probe_build",ctx.cargo+["--lib","--test","accessibility","--no-run","--message-format=json"],3,ctx.tree)
        events=[json.loads(x) for x in log.splitlines() if x.startswith("{")]
        executables={e["target"]["name"]:e["executable"] for e in events if e.get("executable") and e["profile"]["test"]}
        groups=[("exact_apple_tool","access_publication_probe",list(entries)[:4]),
                ("accessibility","status::status_device_is_deleted_when_body_panics",list(entries)[4:])]
        for target,test,names in groups:
            for skip in ["",*names]:
                env=isolation(ctx)
                env.update(ACCESS_BYPASS=skip,TMPDIR=str(ctx.work))
                if not skip: env["ACCESS_CAPTURE"]="1"
                env.pop("EXACT_STATUS_PANIC_DELETE_CHILD",None)
                env.pop("EXACT_TEST_BOOTED_SIMULATOR",None)
                cmd=[executables[target],"--exact",test,"--nocapture"]
                log,row=ctx.run("probe_"+(skip or target),cmd,3,ctx.tool,env)
                assert "1 passed;" in log
                called={name:log.count("ACCESS_CALL "+name+"\n") for name in names}
                missing={name for name,hits in called.items() if not hits}
                assert missing==({skip} if skip else set()),(skip,called)
                row.update(calls=called,skipped=skip,passed=1,command="ACCESS_BYPASS="+skip+" $TEST_BINARY --exact "+test+" --nocapture")
        ctx.report.update(provider_entries=list(entries),refused_bypasses=sum(bool(r.get("skipped")) for r in ctx.report["checks"]))
    finally:
        lib.write_text(before)
        abi.write_text(original)
