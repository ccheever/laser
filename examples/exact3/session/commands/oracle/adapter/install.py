"""Stage the generated ABI as a separate crate. Keep forbid(unsafe_code) on session."""
from pathlib import Path
import hashlib, shutil

def install(tree,work):
    session=tree/"session"
    archive=work/"libcommands.a"
    generated=work/"commands.rs"
    key=hashlib.sha256(archive.read_bytes()+generated.read_bytes()).hexdigest()[:20]
    name="commands_"+key
    dest=session/name
    dest.mkdir()
    (dest/"Cargo.toml").write_text(f"""[package]
name = "{name}"
version = "0.1.0"
edition = "2021"
[lib]
path = "lib.rs"
""")
    shutil.copyfile(generated,dest/"lib.rs")
    shutil.copyfile(archive,dest/("lib"+name+".a"))
    (dest/"build.rs").write_text("""fn main(){
    println!("cargo:rustc-link-search=native={}",std::env::var("CARGO_MANIFEST_DIR").unwrap());
    println!("cargo:rustc-link-lib=static=ARCHIVE");
}
""".replace("ARCHIVE",name))
    manifest=session/"Cargo.toml"
    dep=f'ses_commands = {{package="{name}",path="{name}"}}'
    manifest.write_text(manifest.read_text().replace("[dependencies]","[dependencies]\n"+dep,1))
    lock=tree/"Cargo.lock"
    body=lock.read_text()
    i=body.index("dependencies = [",body.index('name = "exact-session"'))+len('dependencies = [')
    lock.write_text(body[:i]+f'\n "{name}",'+body[i:]+f'\n[[package]]\nname = "{name}"\nversion = "0.1.0"\n')
    path=session/"src/cli.rs"
    path.write_text(installed(path.read_text()))
    verify(path.read_text())
    assert (dest/"lib.rs").read_bytes()==generated.read_bytes()


def verify(code):
    assert hashlib.sha256(code.encode()).hexdigest()==Path("oracle/adapter/cli.sha256").read_text().strip(), "review installed CLI call sites before refreshing the adapter digest"


def installed(source):
    code=source.replace("use crate::client::Client;","use crate::client::Client;\nuse ses_commands as k;")
    i=code.index("pub fn clock_time(")
    j=code.index("\n}",i)+2
    code=code[:i]+Path("oracle/adapter/time.rs").read_text()+code[j:]
    return project(code)


def project(code):
    def replace(start,stop,body):
        nonlocal code
        i=code.index(start)
        j=code.index(stop,i)
        code=code[:i]+body+"\n    "+code[j:]
    def once(old,new):
        nonlocal code
        assert code.count(old)==1,old
        code=code.replace(old,new)
    once('format!("Read the rule for {}", id.name)','render(|dst|k::ses_cli_rule(id.name.as_bytes(),dst))')
    replace("pub(crate) fn not_saved(","/// The session's name:",Path("oracle/adapter/projections.rs").read_text())
    replace("let by_ms = match target(request)", "run(request,", """
    let arg=k::ses_cli_clock(target(request).as_bytes()).unwrap();
    let by_ms=match arg.tag {
        0=>None,1=>Some(arg.value as f64),tag=>return conflicting(&message(tag,"")),
    };""")
    replace('let motion = match (request.string("to")', "run(request,", """
    let (to,by)=(request.string("to"),request.string("by"));
    let arg=k::ses_cli_scroll(to.is_some(),by.is_some(),to.or(by).unwrap_or("").as_bytes()).unwrap();
    let motion=match arg.tag{
        0=>ScrollMotion::Start,1=>ScrollMotion::End,
        2=>ScrollMotion::By(f64::from_bits(arg.value)),3=>ScrollMotion::Offset(f64::from_bits(arg.value)),
        tag=>return conflicting(&message(tag,"")),
    };""")
    replace("if !presented && state.is_none()", "run(request, |r, client|", """
    let settled=request.integer("settled");
    let arg=k::ses_cli_wait(target(request).as_bytes(),request.target.is_some(),shows.is_some(),
        settled.is_some(),state.is_some(),presented,request.host.is_some()).unwrap();
    let until=match arg.tag {
        0=>match crate::condition::compile(&request.cwd,state.unwrap()){
            Ok(until)=>until,Err(msg)=>return Outcome::refused(vec![explained(ids::SESSION_REFUSED,msg)])
        },
        1=>Until::Presented(request.target.as_ref().map(|_|arg.value)),
        2=>Until::Shows{test_id:request.target.clone().unwrap(),text:shows.unwrap()},
        3=>Until::Settled(settled.unwrap() as u64),
        4=>return run(request,|_,client|wait_handle(client,request.target.clone().unwrap(),within_ms)),
        tag=>return conflicting(&message(tag,"")),
    };""")
    replace("let reply = match (body, failed", "run(request,", """
    let status=request.integer("status");
    let arg=k::ses_cli_answer(body.is_some(),failed.is_some(),status.is_some(),status.unwrap_or_default()).unwrap();
    let reply=match arg.tag {
        0=>match std::fs::read(body.unwrap()) {
            Ok(body)=>Reply::Response{status:arg.value as u16,headers:vec![],body},
            Err(e)=>return Outcome::refused(vec![internal(&e.to_string())]),
        },
        1=>Reply::Failed{kind:exact_engine_api::FailureKind::Network,message:failed.unwrap()},
        tag=>return conflicting(&message(tag,"")),
    };
    let parsed=k::ses_cli_ticket(target(request).as_bytes()).unwrap();
    let ticket=(parsed.tag==0).then_some(parsed.value);""")
    replace("if range.is_none() && step.is_some()", "let (diff, applied, design, edit)", """
        let tag=k::ses_cli_set_token(step.is_some(),range.is_some(),r.host.is_some(),r.host.unwrap_or("").as_bytes()).unwrap();
        if tag>=10 {return Err(explained(ids::SESSION_REFUSED,message(tag,&name)))}""")
    replace('let value = match (r.string("value")',"let op = Op::EditStyle", """
        let arg=r.string("value");
        let value=match k::ses_cli_set_style(arg.is_some(),r.flag("remove")).unwrap() {
            0=>StyleChange::Set(arg.unwrap().into()),1=>StyleChange::Remove,
            tag=>return Err(explained(ids::SESSION_REFUSED,message(tag,""))),
        };""")
    replace('if request.flags.get("handle")','acted(app(request)', """
    let choice=k::ses_cli_open(request.flags.get("handle").copied().unwrap_or(false),request.host.is_some()).unwrap();
    if choice>=10 {return conflicting(&message(choice,""))}""")
    once('if request.flags.get("handle").copied().unwrap_or(false) {','if choice==2 {')
    replace('let range = match (r.target.clone()', "let turns = ask", """
        let range=match k::ses_cli_turns_recorded(r.target.is_some(),r.flag("since")).unwrap(){
            0=>Range::Last,1=>Range::At(r.target.clone().unwrap()),2=>Range::Since(r.target.clone()),_=>unreachable!()
        };""")
    once("const VERIFY_WAIT_MS: u64 = 5_000;","")
    once("if at_once { 0 } else { VERIFY_WAIT_MS }","k::ses_cli_verify(at_once).unwrap()")
    replace('let mut text = format!("{url} at {checkpoint}',"Ok(Outcome::new(result, text))","""
        let text=render(|dst|k::ses_cli_reopen(url.as_bytes(),checkpoint.as_bytes(),text_verified.is_some(),text_verified.unwrap_or_default(),dst));
        let mut result=json!({"checkpoint":checkpoint,"url":url});
        if let Some(value)=text_verified {result["text_verified"]=json!(value);}""")
    replace("let count = released.len();","let result = json!", """
    let text=render(|dst|k::ses_cli_settled(url.as_bytes(),checkpoint.as_bytes(),released.len() as u64,&cancelled,dst));""")
    replace("let id = match r.code {", "explained(id, r.message)", """
    let id=match k::ses_cli_refused(r.code as u32).unwrap(){
        0=>return not_running(),1=>return internal(&r.message),
        2=>ids::SESSION_UNKNOWN_CHECKPOINT,3=>ids::SESSION_NOT_REPRODUCED,
        4=>ids::SESSION_WAIT_MISSED,5=>ids::CLI_HOST_UNSUPPORTED,
        6=>ids::SESSION_REFUSED,_=>unreachable!(),
    };""")
    replace("if let Some(t) = turns.iter().find","        // The record names",
        "if let Some(t)=first_refusal(&turns,delivered_reply) {")
    replace("let new = |w: &&Work<CapabilityInfo>|","let (Hosted::Cancelled",
        "let released=release_rows(true,&after,&before);")
    replace("let mine = |w: &&Work<CapabilityInfo>|","let cancelled: Vec<u64>",
        "let released=release_rows(false,&outstanding(client)?,&tickets);")
    replace("let mut listed = listed(r, client)?","let capability = found.ok_or_else",
        "let found=capability(listed(r,client)?,ticket);")
    code+="\n"+Path("oracle/adapter/rows.rs").read_text()
    once("if turns(client)? == from {","if !k::ses_cli_input(from,turns(client)?).unwrap() {")
    once("done.result.is_null() && !done.findings.is_empty()","k::ses_cli_wait_result(done.result.is_null(),!done.findings.is_empty()).unwrap()")
    once("if texts.is_empty() && r.target.is_some() {","let view=k::ses_cli_show(host.as_bytes(),texts.is_empty(),r.target.is_some()).unwrap();\n            if view==2 {")
    once('(host != "ios")','(view==1)')
    once("let text = source.get(range).ok_or_else(|| {", """let text = k::ses_cli_inspect(source.as_bytes(),site.source.start,site.source.end).unwrap().then(||&source[range]).ok_or_else(|| {""")
    once("result.failures.append(&mut result.assertions);\n        failed += usize::from(!result.failures.is_empty());","""failed=k::ses_cli_authored_test(result.failures.len() as u64,result.assertions.len() as u64,failed).unwrap();
        result.failures.append(&mut result.assertions);""")
    replace('let session = ["closed", "running"]', 'let text = format!("closed', """
        refused.extend(not_saved(&left));
        let flags=k::ses_cli_close(r.host.is_some(),refused.len() as u64).unwrap();
        let session=if flags&1!=0 {closed.push(exact_session_host::ENGINE.into());"closed"}else{"running"};""")
    once("refused.extend(not_saved(&left));\n        if refused.is_empty() {","if flags&2==0 {")
    replace("outcome.text.push_str(if verdict", "\n}", """
    if let Some(cause)=cause {outcome.result["commit"]["cause"]=json!(cause);}
    outcome.text.push_str(&render(|dst|k::ses_cli_reply(verdict as u32,cause.is_some(),cause.unwrap_or("").as_bytes(),dst)));""")
    replace('let text = format!(\n        "{}: {} {} {} ({} ms)',"Outcome::new(", """
    let text=handle_line(&info,false);""")
    replace('format!(\n                    "{}: {} {} {} {} ({} ms)',"\n            })","handle_line(h,true)")
    replace('format!(\n                        "{}; taken', "\n                })", """
                    render(|dst|k::ses_cli_leases(l.contention().as_bytes(),l.taken_at_ms,l.expires_at_ms.is_some(),l.expires_at_ms.unwrap_or_default(),l.alive,dst))""")
    once('format!("{} {} {}\\n", w.capability.ticket, w.method, w.url)',
        'render(|dst|k::ses_cli_requests(w.capability.ticket,false,w.method.as_bytes(),w.url.as_bytes(),&[],dst))')
    once('format!("{ticket} call {source} {args} {settled}\\n")',
        'render(|dst|k::ses_cli_requests(ticket,true,source.as_bytes(),args.as_bytes(),settled.as_bytes(),dst))')
    replace("fn attach(app:", "fn not_running()", Path("oracle/adapter/client.rs").read_text())
    replace("/// Attach to the app's session, or start", "pub fn press(", "")
    replace("let cwd = &request.cwd;", "acted(client,", "let client=connection(&request.cwd,k::ses_cli_undo(1,1).unwrap());")
    replace("let result = (|| {\n        let Hosted::Requests(before)", "let done = match result", Path("oracle/adapter/host.rs").read_text())
    once('let found = request.cwd.join("app.contract").is_file();', """app_at(&request.cwd)
}
fn app_at(cwd:&Path)->Result<PathBuf,Diagnostic>{
    let found=cwd.join("app.contract").is_file();""")
    once('found.then(|| request.cwd.clone())','found.then(|| cwd.to_path_buf())')
    from adapter.delivery import delivery
    delivery(replace,once)
    return code.replace("Answer, Code, Op, Range","Answer, Op, Range")
