"""Replace covered command bodies in the disposable session crate."""
from pathlib import Path
import re


def install(tree):
    cli=Path(tree,"session/src/cli.rs")
    source=cli.read_text()
    adapters=Path(__file__).parent
    modules=[]
    for name in ("close","clock","settlement"):
        contents=(adapters/(name+".rs")).read_text()
        assert "crate::k::ses_cli_" in contents
        modules.append("mod k_"+name+" {\n"+contents.replace("crate::k::","ses_bindings::").replace("exact_session::","crate::")+"\n}")
    engine=(adapters/"engine.rs").read_text().replace("crate::k::","ses_bindings::").replace("exact_session::","crate::")
    modules.append("mod k_engine {\nuse super::{k_close as linked,k_settlement as result};\n"+engine+"\n}")
    step=(adapters/"step.rs").read_text().replace("crate::k::","ses_bindings::")
    modules.append("mod k_step {\nuse super::{k_close as linked,k_settlement as result};\n"+step+"\n}")
    bodies={
        "step":"""let (result,text)=k_step::step(host,record,|r|on(client,host,r),||client.checkpoint())?;
    Ok(Outcome::new(result,text))""",
        "settle":"""let (result,text)=k_engine::settle(from,delivered_reply,|op|client.call(op),||client.checkpoint())?;
    Ok(Outcome::new(result,text))""",
        "not_running":'k_close::refused(0,0,"",None)',
        "internal":'k_close::refused(1,0,message,None)',
        "refused":'k_close::refused(r.code as u32,0,&r.message,None)',
        "engine_refused":'k_close::refused(9,verdict as u64,what,None)',
        "reply_owner_refused":'k_close::refused(10,ticket,"",host)',
        "released":'k_settlement::released(w)',
        "report_reply_refusal":'''let r=&outcome.result;
    let cancelled: Vec<u64>=serde_json::from_value(r["cancelled"].clone()).unwrap();
    let (result,text)=k_settlement::settled_at(r["checkpoint"].as_str().unwrap(),r["url"].as_str().unwrap(),
        r["released"].as_array().unwrap(),&cancelled,Some(verdict),cause);
    outcome.result=result;
    outcome.text=text;''',
        "settled_at":'''let (result,text)=k_settlement::settled_at(&checkpoint,&url,&released,&cancelled,None,None);
    Outcome::new(result,text)''',
        "clock_time":'k_clock::clock_time(turns)',
        "conflicting":'Outcome::refused(vec![k_close::refused(11,0,message,None)])',
        "not_saved":'k_close::not_saved(left)',
    }
    for name,body in bodies.items():
        begin=source.index("fn "+name+"(")
        start=source.index("{",begin)+1
        end=source.index("\n}",start)
        source=source[:start]+"\n    "+body+source[end:]
    start=source.index("/// The edits the app took that its origin collection did not save, one finding a way.")
    end=source.index("/// The session's name:",start)
    source=source[:start]+source[end:]
    start=source.index("    let by_ms = match target(request)")
    end=source.index("    run(request,",start)
    source=source[:start]+'''    let by_ms = match ses_bindings::ses_cli_clock(target(request).as_bytes()).unwrap() {
        -1 => None,
        n if n>=0 => Some(n as f64),
        _ => return conflicting("give \x60+<ms>\x60 or \x60settle\x60"),
    };
'''+source[end:]
    start=source.index("    let named = |d: Diagnostic|",source.index("fn asked<"))
    end=source.index("    pick(answer)",start)
    source=source[:start]+'''    let answer = client.call(op).map_err(|r| k_close::refused(r.code as u32,0,&r.message,host))?;
'''+source[end:]
    source=source.replace('explained(ids::SESSION_NO_APP, message).expected("an app directory")',
                          'k_close::refused(13,0,"",None)').replace('    let message = "no app.contract in the current directory";\n','')
    start=source.index('    let (test_id, message) = (',source.index("fn find("))
    end=source.index("\n}",start)
    source=source[:start]+'''    match sync(client, Question::Find { test_id:test_id.into() })? {
        Answered::Node(Some(node)) => Ok(node),
        _ => Err(k_close::refused(12,0,test_id,None)),
    }'''+source[end:]
    source=source.replace("Answer, Code, Op, Range","Answer, Op, Range")
    source=source.replace("StyleChange, Through","StyleChange")
    assert source.count("pub(crate) fn not_saved(")==1
    assert "fn edits_not_saved(" not in source and "Code::" not in source
    cli.write_text(source+"\n"+"\n".join(modules)+"\n")
    return sorted([*bodies,"edits_not_saved"])
