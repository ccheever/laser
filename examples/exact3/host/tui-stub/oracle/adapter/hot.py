"""Install K decisions in the isolated copy. Leave the VM calls in place."""
from pathlib import Path
import re

def hot(code):
    def edit(old,new,count=1):
        nonlocal code
        assert code.count(old)==count,(old,code.count(old))
        code=code.replace(old,new)
    def span(begin,end,body):
        nonlocal code
        a=code.index(begin)
        b=code.index(end,a+len(begin))
        code=code[:a]+body+code[b:]
    edit("use std::collections::HashMap;",Path("oracle/adapter/hot.rs").read_text())
    span("struct HotReloadCtx {","    status: ReloadStatus,",
         "struct HotReloadCtx {\n    session: [u64;5],\n")
    span("            enabled,\n            active_gen: 0,", "            status,",
         "            session: hot_init(enabled),\n")
    edit("    next_req_id: u64,","")
    edit("            next_req_id: 1,","")
    for field,role,rust,resource in (
        ("on_commits",5,"HashMap<u64, Vec<HostRoot>>","HostRoot"),
        ("disposers",6,"HashMap<u64, Vec<HostRoot>>","HostRoot"),
        ("status_listener_gens",17,"Vec<(u64, usize)>","usize"),
        ("pending_promises",18,"HashMap<u64, HostRoot>","HostRoot"),
        ("staging_timers",13,"Vec<(bool, HostRoot)>","(bool,HostRoot)"),
    ):
        edit(f"{field}: {rust},",f"{field}: TuiRoots<{resource}>,")
        edit(f"{field}: {rust.split('<')[0]}::new(),",f"{field}: TuiRoots::new({role}),")
    edit(".entry(active_gen).or_default().push(root);",".add(active_gen, root);",2)
    edit("ctx.status_listener_gens.push((active_gen, idx));","ctx.status_listener_gens.add(active_gen, idx);")
    edit("ctx.staging_timers.push((is_interval, id_root));","ctx.staging_timers.add(active_gen,(is_interval,id_root));")
    edit("std::mem::take(&mut ctx.staging_timers)","ctx.staging_timers.take(0)",2)
    edit("ctx.pending_promises.insert(req_id, pinned);","ctx.pending_promises.add(req_id, pinned);",2)
    edit("ctx.pending_promises.remove(&req_id)","ctx.pending_promises.take(req_id).pop()")
    edit(".remove(&target_gen).unwrap_or_default()",".take(target_gen)",2)
    edit("ctx.on_commits.remove(&target_gen)","Some(ctx.on_commits.take(target_gen))")
    span("        let mut s_idx = Vec::new();","        (d, oc, s_idx,",
         "        let s_idx = ctx.status_listener_gens.take(target_gen);\n")
    edit("disposers.into_iter().rev()","disposers")
    edit("if !existing.is_undefined() {","""let action=ffi::tui_hot_state(!existing.is_undefined(),
                vm.root_at(r_init).is_object(),vm.root_at(r_mig).is_object()).unwrap();
            if action==2 || action==3 {""")
    edit("if mig.is_object() {","if action==3 {")
    edit("if !init.is_object() {","if action==0 {")
    span("            let (enabled, staging, active_gen)","                // Initial boot",
         """            let (action,active_gen)=HOT_CTX.with(|c|{
                let mut b=c.borrow_mut();
                let ctx=b.as_mut().expect("HOT_CTX");
                (ctx.step(5,0),ctx.session[1])
            });
            if action==3 {
""")
    span("            let (enabled, active_gen)","            let root = vm.pin_host_root(cb,",
         """            let (action,active_gen)=HOT_CTX.with(|c|{
                let mut b=c.borrow_mut();
                let ctx=b.as_mut().expect("HOT_CTX");
                (ctx.step(6,0),ctx.session[1])
            });
            if action==0 { return Ok(JsValue::UNDEFINED); }
""")
    span("            let (enabled, active_gen, r_arr, r_unsub)","                return Ok(vm.root_at(r_unsub));",
         """            let (action,active_gen,r_arr,r_unsub)=HOT_CTX.with(|c|{
                let mut b=c.borrow_mut();
                let ctx=b.as_mut().expect("HOT_CTX");
                (ctx.step(17,0),ctx.session[1],ctx.r_status_listeners,ctx.r_unsub_fn)
            });
            if action==0 {
""")
    edit("&& ctx.enabled","&& ctx.step(10,0)==14")
    edit("if ctx.enabled {","if ctx.step(16,0)==15 {")
    edit("(ctx.enabled, ctx.kernel_metrics.clone())","(ctx.session[0]!=0, ctx.kernel_metrics.clone())")
    edit('            let enabled = HOT_CTX.with(|c| c.borrow().as_ref().expect("HOT_CTX").enabled);','',2)
    edit("            if !enabled {","            let (event,req_id)=request(op);\n            if event==4 {",2)
    for _ in range(2):
        span("            let req_id = HOT_CTX.with(|c| {","            let pinned = vm.pin_host_root","")
    edit("let ev = if op == OP_HOT_APPLY {","let ev = if event==12 {")
    edit("                    ctx.staging,\n                    ctx.active_gen,",
         "                    ffi::tui_hot_step(&mut ctx.session.clone(),13,0).unwrap()==2,\n                    ctx.session[1],")
    span("        ctx.active_gen = active_gen;", "    if !staging && let Some(r_hot_obj)",
         """        let publish=ctx.step(if staging {1} else {2},active_gen);
        ctx.status.generation=ctx.session[3];
        (publish==1).then_some(ctx.r_hot_obj)
    });
""")
    edit("if !staging && let Some(r_hot_obj)","if let Some(r_hot_obj)")
    edit("        ctx.status.generation = generation;","        ctx.step(3,generation); ctx.status.generation=ctx.session[3];")
    edit("        ctx.status = status.clone();","        ctx.step(4,status.generation); ctx.status = status.clone();")
    edit("let hr = if is_interval {","let hr = if ffi::tui_hot_timer(true,is_interval).unwrap()==2 {")
    edit("for (_, id_root) in timers {","for (interval, id_root) in timers {\n        assert_eq!(ffi::tui_hot_timer(false,interval).unwrap(),0);")
    return code
