from pathlib import Path


def include_private(rust, examples):
    s=(rust/"apple/tool/src/simulator.rs").read_text()
    events=s[s.index("/// One event observed"):s.index("/// The simulator commands")]
    pin=s[s.index("#[derive(Clone, Copy, serde::Deserialize)]"):s.index("/// The common simulator")]
    validate=s[s.index("    fn validate_booted"):s.index("#[cfg(test)]")]
    parser=s[s.index("        let pid: i32 = answer"):s.index("        self.pids.push(pid);")]
    items=events+pin+"impl SimulatorPin<'_> {\n"+validate
    items+="fn parse_answer(answer:&str) -> Result<i32> {\n"+parser+"    Ok(pid)\n}\n"
    (examples/"private.inc").write_text(items)
    (examples/"device_private.inc").write_text(Path("oracle/private.rs").read_text())
    tests=rust/"apple/tool/tests/simulator"
    press=(tests/"press.rs").read_text()
    qual=(tests/"qualification.rs").read_text()
    # Preserve the test bodies. Interpose at the helper call to capture
    # every seed immediately before the original helper evaluates it.
    q=qual[qual.index("fn diagnostic"):qual.index("pub(crate) fn qualify")]
    q=q.replace("fn qualify_with(", "fn original_qualify(")
    q+=qual[qual.index("#[test]"):].replace("#[test]", "")
    p=press.replace("#[test]", "")
    notes=(tests/"notes.rs").read_text()
    compare=notes[notes.index("fn compare_mode("):notes.index("#[test]",notes.index("fn compare_mode("))]
    checks=notes[notes.index("fn note_checks("):notes.index("pub(crate) fn case_names")]
    checks=checks.replace("super::fixtures::products::qualify(", "qualify(")
    qualify=qual[qual.index("pub(crate) fn qualify("):qual.index("#[test]")]
    qualify=qualify.replace("../../../awaited.toml","../../awaited.toml").replace("qualify_with(", "original_qualify(")
    (examples/"fixture.inc").write_text(q+p+compare+checks+qualify)
    reader=(tests/"reader.rs").read_text()
    fixtures=(tests/"fixtures.rs").read_text()
    shape=fixtures[fixtures.index("use exact_scene"):fixtures.index("fn app(")]
    reader=reader.replace("#[test]\nfn accepting_", "pub fn accepting_")
    reader=reader.replace("if $a != $b {", "if differs(&$a, &$b, &$what) {")
    reader=reader.replace("if actual != self.expected.row::<R>(id).map(|(r, _)| *r) {",
        'if differs(&actual, &self.expected.row::<R>(id).map(|(r, _)| *r), &format!("{:?} {id}", R::TABLE)) {')
    reader=reader.replace("if accepted != wanted {", 'if differs(&accepted, &wanted, &"acceptance") {')
    reader=reader.replace("        failures\n    }\n    assert!(attempt", '''        emit(&failures);
        failures
    }
    assert!(attempt''')
    (examples/"reader.inc").write_text(shape+"\nmod reader {\n"+Path("oracle/reader.rs").read_text()+reader+"\n}\n")
    suite=(tests.parent/"simulator.rs").read_text()
    checks=suite[suite.index("fn check("):suite.index("fn named(")]
    label=suite[suite.index("fn label_matches_scene("):suite.index("fn rect(")]
    label=label.replace("fn label_matches_scene(", "fn original_label(")
    pairs=suite[suite.index("fn sample_launches("):suite.index("/// What no check")]
    pairs=pairs.replace("    let expected: Vec<_>",'    println!("{}",json!(["pairs",order,reading]));\n    let expected: Vec<_>')
    (examples/"suite.inc").write_text((checks+label+pairs).replace("#[test]",""))
    url=(tests/"url.rs").read_text()
    data=url[url.index("const ROOT:"):url.index("/// Launches hello")]
    for name,signature in [("self_open","running_check(trace:&Trace,start:&str,first:Expect,url:&str,then:Expect)"),
                           ("cold","cold_check(trace:&Trace,location:&str,expect:Expect)")]:
        part=url[url.index("fn "+name+"("):]
        body=part[part.index("    let result = (|| {"):part.index("    let screenshot = finish")]
        data+="fn "+signature+" -> Result<()> {\n"+body+"    result\n}\n"
    (examples/"url.inc").write_text(data+Path("oracle/url.rs").read_text())
    from observations import observations
    observations(tests,examples)
    launch=(rust/"apple/tool/src/launch.rs").read_text()
    dist=launch[launch.index("pub fn distribution("):]
    dist=dist[:dist.index("\n}")]
    # Capture operands immediately before json! would erase nonfinite values.
    sort=dist[dist.index("    let mut sorted"):dist.index("    json!")]
    median=dist.split('"medianMs": ')[1].split(",")[0]
    spread=dist.split('"spreadMs": ')[1].split("}")[0]
    difference=suite[suite.index("    let difference = std::array::from_fn"):]
    difference=difference[:difference.index(";")+1]
    (examples/"float.inc").write_text("""
    const ROUNDS:usize=10;
    fn dist(values:&[f64;ROUNDS])->Vec<u64>{
    """+sort+"""
        let mut bits=values.map(f64::to_bits).to_vec();
        bits.push(("""+median+""").to_bits());
        bits.push(("""+spread+""").to_bits());
        bits
    }
    pub fn run(){
        let edges=[-0.0,0.0,f64::INFINITY,f64::NEG_INFINITY,f64::NAN,f64::from_bits(1),-1.0,1.0,-f64::MAX,f64::MAX];
        for shift in 0..edges.len(){
            let hello=std::array::from_fn(|i|edges[(i+shift)%10]);
            let reference=std::array::from_fn(|i|edges[(9+shift-i)%10]);
    """+difference+"""
            let expected=[dist(&hello),dist(&reference),dist(&difference)].concat();
            println!("{}",serde_json::json!(["float",hello.map(f64::to_bits),reference.map(f64::to_bits),expected]));
        }
    }
    """)
    core=(tests/"core.rs").read_text()
    label=core[core.index("fn label("):core.index("/// The two engines")]
    (examples/"core.inc").write_text(checks+label+'''
    pub fn run(){
        let base=json!({"sessions":[{"revision":1,"nodes":[{"class":"UILabel","text":"Hello world","frame":[1,2,3,4],"sceneFrame":[1,2,3,4]}]}]});
        for key in ["ok","class","text","frame","revision","nodes","sessions","empty"] {
            let mut tree=base.clone();
            match key {
                "ok"=>(),
                "empty"=>tree=json!({}),
                "sessions"=>tree[key]=json!([]),
                "nodes"=>tree["sessions"][0][key]=json!([]),
                "revision"=>tree["sessions"][0][key]=json!(2),
                _=>tree["sessions"][0]["nodes"][0][key]=json!("other")
            }
            println!("{}",json!(["core",tree.to_string(),label(&tree).err().unwrap_or_default()]));
        }
    }''')
    geometry=(tests/"geometry.rs").read_text()
    comparison=geometry[geometry.index('        let label = &session'):geometry.index("    })();")]
    (examples/"geometry.inc").write_text(checks+'''
    const LARGER:&str="extra-extra-large";
    fn check_resize(session:&Value,made:&Value,first:&Value)->Check{
    '''+comparison+'''
    }
    pub fn run(){
        for key in ["ok","sceneFrame","revision","missing","first","frame","fontSize","empty"] {
            let mut session=json!({"revision":2,"nodes":[{"frame":[1,2,3,4],"sceneFrame":[1,2,3,4],"fontSize":24}]});
            let mut made=session.clone();
            let mut first=json!({"sessions":[{"nodes":[{"frame":[1,2,1,1]}]}]});
            match key {
                "ok"=>(),
                "sceneFrame"=>session["nodes"][0][key]=json!([1]),
                "revision"=>session[key]=json!(1),
                "missing"=>session["revision"]=Value::Null,
                "first"=>first["sessions"][0]=session.clone(),
                "empty"=>made=json!({}),
                _=>made["nodes"][0][key]=json!(12)
            }
            let error=check_resize(&session,&made,&first).err().unwrap_or_default();
            println!("{}",json!(["geometry",json!({"session":session,"made":made,"first":first}).to_string(),error]));
        }
    }''')
