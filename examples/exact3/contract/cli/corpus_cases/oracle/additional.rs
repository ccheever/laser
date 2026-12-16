pub fn source_graph(p: &Path) -> contract::SourceGraph {
    let graph = contract::source_graph(p);
    let base = p.parent().unwrap().canonicalize().unwrap();
    let local = |path: &Path| path.strip_prefix(&base).unwrap_or(path).display().to_string();
    for row in &graph.sources {
        println!("graph-source\t{}\t{:?}", local(&row.path), row.origin);
    }
    for pkg in &graph.packages {
        println!("graph-package\t{}\t{}\t{}\t{}", pkg.name, pkg.version, local(&pkg.root), local(&pkg.manifest));
    }
    for path in &graph.consulted {
        println!("graph-read\t{}", local(path));
    }
    for name in ["app.ts","package.json","node_modules/@fixture/clip/package.json","node_modules/@fixture/clip/exact.json"] {
        println!("graph-input\t{name}\t{}",hex(&std::fs::read_to_string(base.join(name)).unwrap()));
    }
    observe(13, &std::fs::read_to_string(p).unwrap(), &[], "");
    graph
}

pub fn build(p: &Path, output: &std::process::Output, json: bool) {
    let raw = if json { &output.stdout } else { &output.stderr };
    let text = std::str::from_utf8(raw).unwrap().replace(p.to_str().unwrap(), "$FILE");
    let source=std::fs::read_to_string(p).unwrap();
    println!("build\t{json}\t{}\t{}",output.status.code().unwrap(),hex(&text));
    observe(if json { 14 } else { 15 }, &source, text.as_bytes(), "");
}

pub fn bake<D: contract::DataSource>(plan: Plan, data: D) -> Result<Plan, contract::BakeError> {
    let before=plan.encode();
    let result=contract::bake(plan, data);
    let mut buffer=String::new();
    for b in &before { buffer.push_str(&format!("{b:02x}")); }
    print!("bake\t{buffer}\t");
    match &result {
        Ok(out) => {
            for b in out.encode() { print!("{b:02x}"); }
            println!("\t{}",out.resources.iter().map(|r| r.initial.len.to_string()).collect::<Vec<_>>().join(","));
        },
        Err(e) => println!("\t{e}"),
    }
    result
}
