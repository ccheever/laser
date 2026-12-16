"""Install the published Plan and route providers in the joined driver."""
from pathlib import Path
import re
import shutil
import pieces

ROOT = Path("inputs")
ROUTE = Path("vendor/route/shared/route_table.lsrk")
PLAN = Path("vendor/plan/shared/stdlib.lsrk")
RECORDS = PLAN.with_name("records.lsrk")
FILES = [ROUTE, PLAN, RECORDS, ROOT/"roster.lsrk", ROOT/"route_loan.lsrk", ROOT/"branches.lsrk"]
BINDINGS = {"ct_branch_step", "ct_plan_call", "ct_plan_arity", "ct_plan_spec", "ct_route_input_fields"}

def replace(s,a,b,n=1):
    assert s.count(a)==n,(a,s.count(a),n)
    return s.replace(a,b)

def interfaces():
    route=re.sub(r"(?m)^(?:  )+",lambda m:"\t"*(len(m[0])//2),ROUTE.read_text())
    plan=pieces.select([(RECORDS,["PlanBytes"]),
        (PLAN,["PLAN_STDLIB_COUNT","PLAN_STDLIB_TEXT","PLAN_STDLIB_ROWS","PLAN_STDLIB_PARAMS",
               "plan_stdlib_word","plan_stdlib_pair","plan_stdlib_absent","plan_stdlib_is",
               "plan_stdlib_from_name","plan_stdlib_param_count","plan_stdlib_param",
               "plan_stdlib_result","plan_stdlib_call_min_arity"])])
    return "\n".join([plan,route,*(p.read_text() for p in FILES[3:])])

def augment(s):
    s=replace(s,"let error=rtCheck(t:,edit h:)\n\tif h[5]!=0:",
                "let error=route_table_check(t:,edit h:)\n\tif error==4294967295 or h[5]!=0:")
    return s+"\n"+interfaces()

def install(ctx,src):
    shutil.copy(ctx.root/"oracle/plan_provider.rs",src)
    p=src/"lib.rs"
    body=replace(p.read_text(),"pub struct Shapes {","pub struct Shapes {\n    ct_route_input: Option<Arc<Vec<u32>>>,")
    first=body.index("pub fn infer_recording_ternaries(")
    last=body.index("/// The two arms of a ternary",first)
    shutil.copy(ctx.root/"oracle/branch_services.rs",src)
    body=body[:first]+'include!("branch_services.rs");\n\n'+body[last:]
    p.write_text(body+"\nmod plan_provider;\n")
    p=src/"ca_input.rs"
    s=p.read_text()
    start=s.index("pub fn invocation(")
    end=s.index("pub fn spec_arg",start)
    t=replace(s[start:end],"Stdlib::from_name(name)","crate::plan_provider::find(name)")
    t=replace(t,"v.min_arity()","crate::plan_provider::arity(v).0")
    t=replace(t,"v.params().len()","crate::plan_provider::arity(v).1")
    p.write_text(s[:start]+t+s[end:])
    p=src/"ca_invoke.rs"
    s=replace(p.read_text(),"Stdlib::from_name(name)","crate::plan_provider::find(name)",2)
    s=replace(s,"    if op == 12 {","    let signature=crate::plan_provider::signature(f);\n    if op == 12 {")
    s=replace(s,"f.min_arity() as u32","signature.minimum")
    s=replace(s,"f.params().iter()","signature.params.iter()")
    s=replace(s,"zip(f.params())","zip(&signature.params)")
    s=replace(s,"f.returns()","&signature.result",2)
    p.write_text(s)
    p=src/"route_table.rs"
    s=replace(p.read_text(),"-> (u32, Vec<u8>)","-> (u32, Vec<u8>, Vec<u32>)")
    s=replace(s,"return ((word >> 32) as u32, dst);","return ((word >> 32) as u32, dst, region);")
    s=replace(s,"    let (code, data) = route_request",'''    checked_route_input(decl,t).map(drop)
}
fn checked_route_input(decl:&contract_syntax::RoutesDecl,t:&exact_route::Table)->Result<Vec<u32>,TypeError>{
    let (code, data, region) = route_request''')
    s=replace(s,"0 => return Ok(()),","0 => return Ok(region),")
    p.write_text(s)
    p=src/"route_decl.rs"
    s=replace(p.read_text(),"    check_table(r, &t)?;","    let checked_input=checked_route_input(r,&t)?;")
    s=replace(s,"route_records(shapes, &t);","route_records(shapes, &checked_input);\n        shapes.ct_route_input=Some(std::sync::Arc::new(checked_input));")
    s=replace(s,"table: &exact_route::Table","region: &[u32]")
    s=replace(s,'let (_, bytes) = route_request(table, 2, 0, "");','''let mut bytes=vec![0;256];
                loop {
                    let n=k::ct_route_input_fields(region,&mut bytes).unwrap();
                    if n==u32::MAX{bytes.resize(bytes.len()*2,0);continue}
                    assert!(n as usize<=bytes.len());
                    bytes.truncate(n as usize);
                    break;
                }''')
    p.write_text(s)

def prepare(ctx):
    ctx.providers=True
    ctx.report["provider_inputs"]={str(p):ctx.sha(p) for p in
        [*FILES, Path("oracle/providers.py"),Path("oracle/plan_provider.rs"),
         Path("oracle/provider_exercise.rs"),Path("oracle/branch_exercise.rs"),
         Path("oracle/branch_services.rs"),Path("oracle/combined.py"),Path("oracle/assembly.py")]}
    ctx.assembly.join(ctx)
    ctx.assembly.replay_joined(ctx)
    ctx.build_reference()
    import combined
    combined.check(ctx)
    assert ctx.sha(Path(ctx.laser))==ctx.report["compiler_sha256"]
    if ctx.pin_file.is_file():assert ctx.pin_file.read_text().strip()==ctx.pin
    ctx.report["entry"]="./check.sh providers"
    import json
    (ctx.work/"providers-evidence.json").write_text(json.dumps(ctx.report,indent=2)+"\n")
