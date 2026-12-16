"""Lift private definitions and request expressions verbatim from cli.rs.

At a suspension record which external operation was asked for. No session
is required for this part. The package tests run real operations as well.
"""
def extract(tree,work):
    src=(tree/"session/src/cli.rs").read_text()
    def between(start,stop,s=src):
        i=s.index(start)
        return s[i:s.index(stop,i)]
    def item(name):
        i=src.index("fn "+name+"(")
        return src[i:src.index("\n}",i)+2]+"\n"
    s="".join(item(n) for n in ("explained","record","not_saved","edits_not_saved","settled_at",
                                  "target","not_running","internal","refused","handle_outcome","report_reply_refusal"))
    s+="""
type Choice=Result<(u32,u64),String>;
fn conflicting(message:&str)->Choice {Err(message.into())}
fn clock(request:&Request)->Choice {
""" + between("let by_ms = match target(request)", "run(request,") + """
    Ok(by_ms.map_or((0,0),|n|(1,n as u64)))
}
fn scroll(request:&Request)->Choice {
""" + between("use exact_engine_api::ScrollMotion;", "run(request,") + """
    Ok(match motion {ScrollMotion::Start=>(0,0),ScrollMotion::End=>(1,0),
        ScrollMotion::By(n)=>(2,n.to_bits()),ScrollMotion::Offset(n)=>(3,n.to_bits())})
}
"""
    wait=between("let within_ms = request.integer","run(request, |r, client|")
    wait=wait.replace("return run(request, |_, client| wait_handle(client, handle, within_ms));","return Ok((4,0));")
    wait=wait.replace(between("match crate::condition::compile","\n            }",wait),"return Ok((0,0))")
    s+="""
fn wait(request:&Request)->Choice {
"""+wait+"""
    Ok(match until {Until::Presented(v)=>(1,v.unwrap_or(0)),Until::Shows{..}=>(2,0),Until::Settled(_)=>(3,0),_=>unreachable!()})
}
"""
    answer=between("let (body, failed)","let ticket: Option")
    answer=answer.replace("std::fs::read(&body)","Ok::<_,std::io::Error>(vec![])").replace("Outcome::refused(vec![internal(&e.to_string())])","Err(e.to_string())")
    s+="""
fn answer(request:&Request)->Choice {
"""+answer+"""
    Ok(match reply {Reply::Response{status,..}=>(0,status as u64),Reply::Failed{..}=>(1,0),_=>unreachable!()})
}
fn ticket(request:&Request)->Choice {
"""+between("let ticket: Option","run(request,")+"""
    Ok(ticket.map_or((1,0),|x|(0,x)))
}
fn token(r:&Request)->Choice {
"""+between("let name = target(r).to_string();","let (diff, applied, design, edit)")+"""
    Ok((range.is_some() as u32,0))
}
fn style(r:&Request)->Choice {
"""+between('let value = match (r.string("value")',"let op = Op::EditStyle")+"""
    Ok((matches!(value,StyleChange::Remove) as u32,0))
}
fn open(request:&Request)->Choice {
"""+between('if request.flags.get("handle")','acted(app(request)')+"""
    Ok((if request.host.is_none(){0}else if request.flag("handle"){2}else{1},0))
}
fn range(r:&Request)->Choice {
"""+between("let range = match (r.target.clone()", "let turns = ask")+"""
    Ok((match range {Range::Last=>0,Range::At(_)=>1,Range::Since(_)=>2},0))
}
"""+between("const VERIFY_WAIT_MS:","/// The receipt")+"""
fn verify(request:&Request)->Choice {
"""+between('let at_once = request.flags.get("handle")','match wait_handle(')+"""
    Ok((0,within_ms))
}
fn reopen(url:&str, checkpoint:&str, text_verified:Option<bool>)->String {
"""+between('let mut text = format!("{url} at {checkpoint}',"Ok(Outcome::new(result, text))")+"""
    text
}
"""
    s=s.replace("fn token(r:&Request)->Choice","fn token(r:&Request)->Result<(u32,u64),Diagnostic>").replace("fn style(r:&Request)->Choice","fn style(r:&Request)->Result<(u32,u64),Diagnostic>")
    (work/"private.rs").write_text(s.replace("let value = match (r.string", "let value: StyleChange<String> = match (r.string"))
    closed=(tree/"session/src/origin_tests/closed.rs").read_text()
    import re
    rows=re.findall(r"said\(([0-9_, ]+)\)",closed)
    assert rows
    (work/"close.rs").write_text("["+ ",".join("("+r+")" for r in rows)+"]")
    # Keep the actual predicates, formatting expressions and capture
    # order visible. The surrounding struct values supply their inputs.
    extra="""
pub(super) fn losses(left:&api::Ended)->Vec<Diagnostic>{not_saved(left)}
pub(super) fn accepted(t:&Turn, delivered_reply:Option<u64>)->bool {
    !("""+between("t.verdict != Verdict::Accepted","\n    }) {",src[src.index("fn settle("):])+""")
}
fn listed(h:&api::WorkHandle)->String {
"""+between('format!(\n                    "{}: {} {} {} {} ({} ms)',"\n            })")+"""
}
fn lease(l:&exact_session_host::lease::Lease)->String{
"""+between('format!(\n                        "{}; taken', "\n                })")+"""
}
fn case(code:Code)->String{refused(Refused::new(code,"reason")).id}
fn start(line:&str)->bool{"""+between('matches!(line.trim()', " {")+"""}
fn policy(){
"""+(work/"policy.rs").read_text()+"\n}\n"
    extra=extra.replace("/*line*/",between('format!("{} {} {}\\n", w.',";"))
    extra=extra.replace("/*call*/",between('format!("{ticket} call',";"))
    extra=extra.replace("/*fresh*/",between("!before.contains",";"))
    extra=extra.replace("/*mine*/",between("tickets.contains",";"))
    extra=extra.replace("/*missing*/",between("texts.is_empty() &&"," {").replace("r.target.is_some()","named"))
    extra=extra.replace("/*selected*/",between('(host != "ios")',"\n"))
    extra=extra.replace("/*refused*/",between('done.result.is_null()',";"))
    extra=extra.replace("/*failed*/",between("failed += usize",";"))
    extra=extra.replace("/*ticket*/",between("let (ticket, source","text +="))
    extra=extra.replace("/*input*/",between("turns(client)? == from"," {").replace("turns(client)?","after"))
    with (work/"private.rs").open("a") as f: f.write(extra.replace("fn policy()","pub(super) fn policy()"))
