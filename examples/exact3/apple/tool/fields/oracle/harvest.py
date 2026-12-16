"""Compile test modules beside their fixtures, adding observation points only."""
from pathlib import Path
import json,os,shutil,re

def simulator(work,rust,run,libs):
    root=work/"capture"
    d=root/"apple/tool/tests"
    (d/"simulator").mkdir(parents=True,exist_ok=True)
    for name in ("scene","apps","apple/awaited.toml","apple/fixtures.toml","apple/tool/tests/hourly","apple/tool/tests/carrier"):
        if not (root/name).exists(): (root/name).symlink_to(rust/name)
    src=rust/"apple/tool/tests"
    shutil.copyfile(src/"simulator.rs",d/"simulator.rs")
    for path in (src/"simulator").glob("*.rs"):
        text=path.read_text()
        if path.name=="fixtures.rs":
            schema=(src/"simulator/schema.rs").read_text()
            first=schema.index("    let sequences = (0..n)")
            pairs=schema[first:schema.index("    compare_schema_sequences",first)]
            text+="\n"+Path("oracle/simulator.rs").read_text().replace("// PAIR_ITERATOR",pairs)
        if path.name=="products.rs":
            def piece(first,last,start=0):
                i=text.index(first,start)
                return text[i:text.index(last,i)]
            # Only replace host effects in the three ignored fixtures.
            button=piece("    let mut t = list();","    assert_future_piece",text.index("fn native_button_has"))
            slop=piece("    let mut t = list();","    assert_future_piece",text.index("fn authored_hit_slop"))
            window=piece("    let node_id = 17;","    let mut device",text.index("fn first_window_read_uses"))
            identity=piece("        let rows = record","    }\n    Ok(())",text.index("fn first_window_read_uses"))
            clock=piece("    let map = String","    Ok(())")
            cases=piece("    let cases = [","    for row in table",text.index("fn awaited_list_names"))
            predicate=piece("name == super::schema::CLIP_READER_CASE",',\n            "awaited comparison')
            addition=Path("oracle/products.rs").read_text()
            for key,body in [("BUTTON",button),("SLOP",slop),("WINDOW",window),("IDENTITY",identity),
                             ("CLOCK",clock),("CASES",cases),("PREDICATE",predicate)]:
                addition=addition.replace("// "+key,body)
            text+="\n"+addition
        if path.name=="notes.rs":
            text=text.replace('let dir = root().join(format!(', 'let dir = std::env::current_dir().unwrap().join(format!(')
            text+="\n"+Path("oracle/notes.rs").read_text()
            original='    compare_mode(record, expected, true)'
            assert text.count(original)==1
            text=text.replace(original,'''    let r=compare_mode(record,expected,true);
    println!("VECTOR {}",json!(["notes",record,expected,r.is_ok()]));
    r''')
        (d/"simulator"/path.name).write_text(text)
    names="exact_apple_tool exact_apple_session exact_engine_api exact_engine_slice exact_loader exact_op exact_scene png serde_json toml contract libc"
    env=dict(os.environ,CARGO_MANIFEST_DIR=str(rust/"apple/tool"))
    run(["rustc","--edition=2021","--test",d/"simulator.rs","-o","sim-capture",*libs(tuple(names.split()))],env=env)
    output=run([work/"sim-capture","--nocapture","--test-threads=1","capture_fields",
                "engine_refusals_and_presenter_failures_are_checked_independently",
                "notes_delivery_and_cancellation_mutations_are_refused"])
    assert "7 passed" in output,output[-300:]
    return "".join(line.split("VECTOR ",1)[1]+"\n" for line in output.splitlines() if "VECTOR " in line)

if __name__=="__main__":
    from check import work,rust,run,libs
    (work/"sim.jsonl").write_text(simulator(work,rust,run,libs))

def launch(work,rust,run,libs):
    tool=rust/"apple/tool"
    code=(tool/"src/simulator.rs").read_text()
    methods=[]
    for name in ("start","launch"):
        start=code.index("    pub fn "+name+"(")
        methods.append(code[start:code.index("\n    }",start)+6])
    sim=tool/"tests/simulator"
    fields=(sim/"fields.rs").read_text()
    notes=(sim/"notes.rs").read_text()
    schema=(sim/"schema.rs").read_text()
    def array(s,anchor):
        a=s.index(anchor)+len(anchor)
        return s[a:s.index(']',a)+1]
    constants=["const FIELD_SEEDS:&[(&str,&str)]=&"+array(fields,"for (seed, message) in "),
               "const STATE_SEEDS:&[&str]=&"+array(fields,"for seed in "),
               "const NOTE_SEEDS:&[&str]=&"+array(notes,"for seed in "),
               "const PAINT_SEEDS:&[(&str,&str)]=&"+array(schema,"let seeds = ")]
    (work/"launch.inc").write_text(";\n".join(constants)+";\nimpl Simulator {\n"+"\n".join(methods)+"\n}\n")
    shutil.copyfile("oracle/launch.rs",work/"launch.rs")
    run(["rustc","--edition=2021","launch.rs","-o","launch",*libs(("serde_json","exact_apple_tool"))])
    return run([work/"launch"])

def plans(work,rust,run,libs):
    from adapter import views
    tool=rust/"apple/tool"
    src=tool/"tests"
    def function(text,name):
        start=text.index("fn "+name+"(")
        return text[start:text.index("\n}",start)+2]+"\n"
    selection=(tool/"src/selection.rs").read_text()
    fields=(tool/"src/selection/fields.rs").read_text()
    private="".join(function(selection,n) for n in ["control_kind","press_haptics","slider","select_control"])
    private+="".join(function(fields,n) for n in ["field_handles","field_submit","field_completion"])
    controls=(tool/"src/build/control_hooks.rs").read_text().split("#[test]")[0]
    private+="""
struct SwiftHooks { select_control:bool,captured_shown:bool,canvas_field_events:bool,date_picker:bool,growing_textarea:bool }
mod hooks {
"""+controls+"""
pub fn emit(selected:bool,out:&mut String) {
    SwiftHooks{select_control:selected,captured_shown:false,canvas_field_events:false,date_picker:false,growing_textarea:false}.emit_control_hooks(out)
}
}
"""
    slider=(src/"slider.rs").read_text().split("for (name, control, selected) in ")[1].split("] {")[0]+"]"
    private+="const SLIDERS:&[(&str,&str,bool)]=&"+slider+";\n"
    (work/"private.inc").write_text(private)
    (work/"views.rs").write_text(views())
    fields=(src/"fields.rs").read_text()
    body=fields[fields.index("fn field_fixture"):fields.index("#[ignore")].replace("#[test]","")
    body=body.replace("exact_apple_tool::selection::native_hints(","observe(")
    q=function(fields,"the_queue_question_immediately_follows_the_take_entry")
    q=q.replace("../../swift/","").replace("let follows_take =","let original =").replace(
        "    assert!(\n        follows_take(source, field)",'''    let follows_take=|a:&str,b:&str| {
        let ok=original(a,b);
        println!("{}",json!(["queue",a,b,ok]));
        ok
    };
    assert!(
        follows_take(source, field)''')
    q=q.rstrip()[:-1]+'''    assert!(follows_take(&format!("{guard}{source}"),field));
    assert!(!follows_take(source,""));
    let offset=source.find("let taken = exact_canvas_take(session)").unwrap();
    assert!(follows_take(&format!("{}{guard}", &source[offset..]),field));
}
'''
    body+=q+function((src/"fields/completed.rs").read_text(),"completion_source")
    focus=(src/"fields/completed.rs").read_text()
    body+="fn focus_plans() {\n"+focus[focus.index("        for image in [false, true]"):focus.index("            let path = field_source")]+"""
        observe(&plan);
        }
    }
"""
    plist=fields[fields.index("        for forbidden in ["):fields.index("        cache_keys.push")]
    links=fields[fields.index("    assert!(entries.contains"):]
    body+="fn check_plist(plist:&str) {\n"+plist+"}\nfn check_links(entries:&str) -> Result<(),()> {\n"+links
    (work/"plan_tests.inc").write_text(body)
    for path in [rust/"apple/swift/ApplierTake.swift",rust/"apple/swift/Field.swift",src/"fields/completed.contract",
                 src/"fields/field_submit.contract",src/"navigation/field_lifetime.contract",Path("oracle/plans.rs")]:
        shutil.copyfile(path,work/path.name)
    names="exact_apple_tool exact_schema exact_core_plan exact_core_link exact_plan contract serde_json"
    run(["rustc","--edition=2021","plans.rs","-o","plans",*libs(tuple(names.split()))])
    return run([work/"plans"])

def probes(work,rust,run,libs):
    src=(rust/"apple/tool/tests/ios_keyboard_resize.rs").read_text()
    body=src[src.index("    let swift_dir ="):src.index("    let compile_full =")].replace("repo_root()","root()").replace("../../swift/HeaderSearch.swift","HeaderSearch.swift")
    body+=src[src.index("    let no_kb_harness ="):src.index("    let no_kb_app =")]
    body+="""
    if FAULT.get()==(0,0) {
        let original=fs::read_to_string(swift_dir.join("App.swift")).unwrap();
        println!("{}",json!(["swift",18,original,app_src]));
        println!("{}",json!(["swift",19,KEYBOARD_RESIZE_HARNESS_SWIFT,no_kb_harness]));
    }
    let tmp=Temp;
    let compile_full=|_:&Path,kb:&str,name:&str| {
        let index=SCRIPT.iter().position(|p|p.0==name).unwrap();
        if FAULT.get()==(0,0) {
            println!("{}",json!(["swift",index,kb_src,kb]));
        }
        PathBuf::from(name)
    };
"""
    body+=src[src.index("    let bin = compile_full"):]
    const=src[src.index("const KEYBOARD_RESIZE_HARNESS_SWIFT"):src.index("#[test]")]
    slider=(rust/"apple/tool/tests/slider.rs").read_text()
    predicates=slider[slider.index("        for token in"):slider.index("\n    }\n}",slider.index("        for token in"))]
    (work/"keyboard.inc").write_text(const+"fn capture_keyboard() {\n"+body+
        '\nfn symbols_ok(selected:bool,symbols:&str) {let name="test";\n'+predicates+'\n}\n')
    shutil.copyfile(rust/"apple/swift/HeaderSearch.swift",work/"HeaderSearch.swift")
    shutil.copyfile("oracle/probes.rs",work/"probes.rs")
    run(["rustc","--edition=2021","probes.rs","-o","probes",*libs(("serde_json","exact_apple_tool"))])
    rows=run([work/"probes"]).splitlines()
    unique=list(dict.fromkeys(rows))
    return "\n".join(unique)+"\n"

def walks(work,rust,run,libs):
    src=(rust/"apple/tool/tests/fields/completed.rs").read_text()
    body=src[src.index("#[derive(Clone, Copy, Debug)]"):src.index("    fs::write(",src.index("fn walk_steps("))]
    body=body.replace("../../../../scene/tables/scene.json","scene.json")
    body+="    Ok(Value::Array(steps))\n}\n"
    names=src.split("enum Case {")[1].split("}")[0]
    body+="use Case::*;\nconst CASES:&[Case]=&["+names+"];\n"
    body+="fn limits(case:Case)->(u32,u32,u32) {\n"
    for key in ("request_bound","turn_bound","count"):
        start=src.index("let "+key+" = match case")
        body+=src[start:src.index("};",start)+2]+"\n"
    body+="(request_bound,turn_bound,count)\n}\n"
    (work/"walk.inc").write_text(body)
    shutil.copyfile(rust/"scene/tables/scene.json",work/"scene.json")
    shutil.copyfile("oracle/walk.rs",work/"walk.rs")
    run(["rustc","--edition=2021","walk.rs","-o","walk",*libs(("serde_json","exact_scene","exact_apple_tool"))])
    return run([work/"walk"])

def diagnostics(work,rust,run,libs):
    src=rust/"apple/tool/tests"
    a=(src/"simulator/fields.rs").read_text()
    b=(src/"fields.rs").read_text()
    def piece(s,begin,end):
        i=s.index(begin)
        return s[i:s.index(end,i)]
    fields=piece(a,"        let errors = record", "\n    }\n    let cases")
    traits=piece(b,'            if seed == "control"','            eprintln!')
    table=piece(a,"for (seed, message) in ","] {").split(" in ")[1]+"]"
    seeds=piece(b,"for seed in ","] {").split(" in ")[1]+"]"
    (work/"diagnostics.inc").write_text("""
const FIELD_SEEDS:&[(&str,&str)]=&"""+table+""";
const TRAIT_SEEDS:&[&str]=&"""+seeds+""";
fn field_ok(seed:&str,message:&str,record:&Value)->bool {
    let mut failures=Vec::new();
"""+fields+"""
    failures.is_empty()
}
fn traits(seed:&str,failures:&[Value]) {
    let row=json!({"failures":failures});
"""+traits+"}\n")
    shutil.copyfile("oracle/diagnostics.rs",work/"diagnostics.rs")
    run(["rustc","--edition=2021","diagnostics.rs","-o","diagnostics",*libs(("serde_json","exact_apple_tool"))])
    return run([work/"diagnostics"])
