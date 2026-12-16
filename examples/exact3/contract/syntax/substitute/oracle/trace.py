"""Tap top-level calls without changing test modules or result handling."""
from pathlib import Path as P
import os,shutil,sys,re
root=P(os.environ["RUST_TREE"])
if not P("work").exists():
    shutil.copytree(root,"work",symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
src=P("work/contract/syntax/src")
# Only log boundaries that cross into this group. Internal calls in the
# reference may be folded into an enclosing K operation.
fields={
    "share": {"share_calls":("body","reply")},
    "inline/subst":{"substituted":("(e,map,records)","reply"),"subst_request":("r","reply")},
    "inline/derives":{"resolved_derives":("c","reply"),"share_props":("(e,names,component)","reply")},
    "inline/calls":{"expand_file":("file.components.iter().map(|c|&c.actions).collect::<Vec<_>>()","(reply.0.components.iter().map(|c|&c.actions).collect::<Vec<_>>(),&reply.1)"),
        "hygiene":("&actions","&actions"),"resolve":("(&actions,&curried_args)","(&actions,&curried_args,&errors)")}
}
for module,ops in fields.items():
    path=src/(module+".rs")
    if sys.argv[1]=="stock":path.write_bytes((root/path.relative_to("work")).read_bytes())
    text=path.read_text()
    for name,(before,after) in ops.items():
        start=text.index("fn "+name+"(") if name!="substituted" else text.index("fn substituted<")
        brace=text.index("{",start)
        end=text.index("\n}",brace)
        sig=text[start:brace]
        if name=="substituted":
            sig=re.sub(r'T:\s*SubstitutionValue',r'T: SubstitutionValue + std::fmt::Debug',sig)
        body=text[brace+1:end]
        text=text[:start]+sig+'''{
    let input=format!("{:?}",'''+before+''');
    let reply=(|| {'''+body+'''
    })();
    {
        use std::io::Write;
        let mut trace=std::fs::OpenOptions::new().create(true).append(true)
            .open(std::env::var_os("SU_TRACE").unwrap()).unwrap();
        trace.write_all(format!("{}\\t'''+name+'''\\t{}\\t{:?}\\n",std::thread::current().name().unwrap_or(""),input,'''+after+''').as_bytes()).unwrap();
    }
    reply'''+text[end:]
    path.write_text(text)
