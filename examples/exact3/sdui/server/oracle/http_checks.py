"""Build the separate transport module and replay the original example fragments."""
from pathlib import Path
import test_report
import os,sys,subprocess,re,json,tempfile,hashlib
base=Path(__file__).resolve().parent
def support():
    # Link the same base text module into a second static library under
    # local names. Avoid exporting a second set of base ABI symbols.
    text=Path("vendor/base/text.lsrk").read_text().replace("@export_abi\n","")
    request=Path("request.lsrk").read_text()+"\n"+Path("parser_messages.lsrk").read_text()
    # Bring in only the two web functions used by the client script.
    from mutate import functions
    for module in ("digest","codec"):
        text+="\n"+Path("vendor/base/"+module+".lsrk").read_text().replace("@export_abi\n","")
    # K requires uniform indentation across a joined source. digest uses two spaces.
    text=re.sub(r"^(?:  )+",lambda m:"\t"*(len(m[0])//2),text,flags=re.M)
    for module,name in (("chunks/chunk_policy","web_inline_digest"),("surfaces/stream","web_sha256_b64")):
        text+="\n"+functions(Path("vendor/web/"+module+".lsrk").read_text())[name]
    shared=re.sub(r"\bbase_", "ss_http_base_", text+"\n"+request)
    return "\n".join(Path(m+".lsrk").read_text() for m in ("transport","messages","scope","hub"))+"\n"+shared

def exercise(work,record=False):
    source=(Path(os.environ["RUST_TREE"])/"sdui/server/examples/sdui_demo_server.rs").read_text()
    def cut(s,a,b):
        i=s.index(a)
        return s[i:s.index(b,i)]
    action=source[source.index('if path == "/api/action"'):]
    chunk=cut(source,"fn write_http_chunk(","fn repo_root(").replace("stream: &mut TcpStream","stream: &mut Vec<u8>")
    query=cut(action,"let clean_sec = match","let name = query")
    fields=cut(action,"let wants_stream = headers","// Hold DemoState")
    update=cut(action,"st.revision += 1;","let (summary_text, island_note)")
    rotate=cut(action,"let latest_delta = if "," {\n").split("if ",1)[1]
    routes=re.findall(r'    if (path == "/api/[^\n]+?) \{',source)
    assert len(routes)==9
    fixture=chunk+"""
fn negotiate(headers:&BTreeMap<String,String>,query:&BTreeMap<String,String>)->(&'static str,bool,Option<u64>,Option<u64>,Option<u64>){
"""+query+fields+"""
(clean_sec,wants_stream,client_epoch,client_skel,client_last_seq)
}
fn action(st:&mut DemoState,name:&str)->bool{
"""+update+rotate+"""
}
fn route(path:&str,method:&str,sandbox:bool)->u32{
if sandbox {return if """+cut(source,'if path == "/artifact/pendulum"',' {\n')[3:]+""" {10}else{0}}
"""+''.join(f'if {test}{{return {i+1}}}\n' for i,test in enumerate(routes))+"0\n}\n"
    fixture+="use std::io::{BufReader,BufRead};\n"+cut(source,"fn inject_demo_assets(","fn collect_files(")
    fixture+=cut(source,"fn read_request(","fn request_host_name(").replace("stream: &mut TcpStream)","stream: &[u8])").replace("stream.try_clone().ok()?","stream").replace("stream: &mut TcpStream,","stream: &mut Vec<u8>,")
    fixture+="fn endpoint(contract:&str,display_host:&str,actual_port:u16)->String{contract"+cut(source,'.replace(\n            "https://sdui-demo.example/api/screen"',';\n    std::fs::write(staged_app')+"}\n"
    fixture+="fn static_fields(rel:&str,base_csp:&String,sandbox_origin:&str)->(&'static str,String){"+cut(source,'let ct = if rel.ends_with','if let Some(base_csp)')+cut(source,'let csp = if rel ==','write_response(')+"(ct,csp)}\n"
    fixture+="fn startup(input:&[&str],actual_port:u16)->(u16,String,u16,String){\n"
    fixture+=cut(source,"let mut port: u16","let app_listener =").replace("std::env::args().skip(1)","input.iter().map(|s|s.to_string())")
    fixture+=cut(source,"let sandbox_bind_port =","let sandbox_listener =")
    fixture+=cut(source,"let display_host =","let root = repo_root()")+"(port,bind,sandbox_bind_port,display_host)}\n"
    root=Path(os.environ["RUST_TREE"])/"sdui/server"
    diagnostics=(root/"src/diagnostics.rs").read_text()
    fixture+="""
use exact_sdui_wire::WireError;
fn wire(diag: JsonlDiagnostic)->u32{
    match diag_to_wire_error(diag){
        WireError::NonTextStringSink=>1,WireError::UnsupportedNodeKind=>2,
        WireError::CyclicParent=>3,WireError::CyclicFormula=>4,
        WireError::BudgetExceeded=>5,WireError::InvalidTag=>0,_=>unreachable!(),
    }
}
"""+cut(diagnostics,'pub(crate) fn diag_to_wire_error','pub(crate) fn json_to_scalar')
    stream=(Path(os.environ["RUST_TREE"])/"web/src/sdui/stream.rs").read_text()
    integrity=cut(stream,"use base64::","use std::collections::")
    integrity+=cut(stream,"pub fn sha256_b64(","/// Build-closed")
    (work/'integrity.rs').write_text(integrity)
    os.environ['HTTP_INTEGRITY']=str(work/'integrity.rs')
    (work/'source.rs').write_text(fixture)
    os.environ["HTTP_SOURCE"]=str(work/'source.rs')
    laser=os.environ["LASER"]
    evidence=dict(commands=[],lean={},mutations=[],compiler=os.environ["K_PIN"])
    def run(*args,bad=False):
        args=list(map(str,args))
        evidence["commands"].append(' '.join(args).replace(str(work),'$HTTP').replace(laser,'$LASER').replace(os.environ["RUST_TREE"],"$RUST_TREE").replace(os.environ["CARGO_TARGET_DIR"],"$CARGO_TARGET_DIR"))
        result=subprocess.run(args,capture_output=True,text=True)
        if result.returncode!=int(bad): raise RuntimeError(result.stdout[:500]+result.stderr[-1000:])
        return result.stdout
    deps=[]
    build=run("cargo","build","--manifest-path",root/"Cargo.toml","--offline","--locked","--release","-p","contract","-p","exact-sdui-server","--lib","--message-format=json")
    for unit in map(json.loads,build.splitlines()):
        for path in unit.get("filenames",[]):
            if path.endswith((".rlib",".so",".dylib")):
                flag="-Ldependency="+str(Path(path).parent)
                if flag not in deps:deps.append(flag)
            if path.endswith(".rlib") and unit["target"]["name"] in ("exact_sdui_server","exact_sdui_wire","serde_json","base64","sha2"):
                if unit["target"]["name"]=="sha2" and "sha2@0.10." not in unit["package_id"]: continue
                if any(x.startswith(unit["target"]["name"]+"=") for x in deps): continue
                deps+=["--extern",unit["target"]["name"]+"="+path]
    run("rustc","--edition=2021","-Cpanic=abort","oracle/http.rs",*deps,"-o",work/'http')
    data=run(work/'http')
    action_source=work/"action.rs"
    action_source.write_text(fixture[fixture.index("fn action("):fixture.index("fn route(")])
    os.environ["ACTION_SOURCE"]=str(action_source)
    for checks,debug in (("no","yes"),("yes","no")):
        run("rustc","--edition=2021","-Coverflow-checks="+checks,"-Cdebug-assertions="+debug,
            "oracle/overflow.rs","-o",work/"overflow")
        data+=run(work/"overflow",checks)
    saved=Path("oracle/http.txt")
    if record:saved.write_text(data)
    assert saved.read_text()==data
    impl=support()
    src=work/"transport.lsrk"
    from audit import audit
    evidence["audit"]=audit(impl)
    src.write_text(impl)
    evidence["source_sha256"]=hashlib.sha256(impl.encode()).hexdigest()
    evidence["vectors_sha256"]=hashlib.sha256(data.encode()).hexdigest()
    program=impl+"\n"+Path("oracle/http_replay.lsrk").read_text()+"\n"
    f=work/"http.lsrk"
    f.write_text(program+data)
    for target in ["native64","wasm32"]:
        v=json.loads(run(laser,"verify",src,"--lean","--target="+target,"--json"))
        assert v['ok'] and v["lean_certify_ok"]
        evidence["lean"][target]={"approved":v["lean_approved_sites"],"residual":v["lean_total_sites"]-v["lean_approved_sites"]}
    r=test_report.report(f,run(laser,"test",f,*test_report.args),False)
    assert r["ok"] and r["passed"]==data.count("pub fn test_ss_")
    evidence["passed"]=r["passed"]
    evidence["arms"]=r["arms"]
    run(laser,"build",f,"--target=wasm32","--release","--lean","--wasm-ld-arg","-zstack-size=2097152","-o",work/"http.wasm")
    evidence["wasm"]=int(run("node","oracle/wasm.js",work/"http.wasm").split()[-1])
    assert evidence["wasm"]==r["passed"]
    from mutate import mutations
    table=[s.split("\t") for s in Path("oracle/http.tsv").read_text().splitlines()]
    fault=work/"http_fault.lsrk"
    fault.write_text(program+mutations(program+data,table))
    r=test_report.report(fault,run(laser,"test",fault,*test_report.args,bad=True),True)
    assert r["failed"]==len(table),r
    evidence["mutations"]=table
    run(laser,"build",src,"--release","--lean","--emit-abi",work,"--static-lib",work/"libtransport.a")
    (work/"http.json").write_text(json.dumps(evidence,indent=2)+"\n")
    print("Transport",evidence["passed"],evidence["lean"],len(table),flush=True)
if __name__=="__main__":
    work=Path(tempfile.mkdtemp())
    print(work,flush=True)
    exercise(work,"record" in sys.argv)
