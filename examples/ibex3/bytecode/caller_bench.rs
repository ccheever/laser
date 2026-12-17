// @ref LLP 0046.044.004#comparison-design — one fixed test, no export
// command. Test inputs, objects and executables stay in private scratch.
#[test]
#[ignore = "requires the pinned Ibex3 source and Apple Arm64 tools"]
fn measured_region_caller() {
    let handoff = std::env::var_os("LASER_HANDOFF").is_some();
    let root = std::env::var("LASER_IBEX3").expect("LASER_IBEX3");
    let csv = std::env::var("LASER_PAIRS").expect("LASER_PAIRS");
    assert!(Path::new(&root).is_absolute() && Path::new(&csv).is_absolute());
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/ibex3/bytecode");
    let source = concat!(
        include_str!("carry.lsrk"),
        "\n",
        include_str!("pass_limit.lsrk"),
        include_str!("quick.lsrk")
    );
    let graph = include_str!("solver_indexed.lsrm");
    let (beam, _) = laser_syntax::compact::lower_selection(source).unwrap();
    let module = laser_ir::elaborate_k("region", &beam, &[], None).0;
    let g = Region::parse(&module, graph).unwrap();
    let (proof, test) = g.exact_caller("limited", LIMIT).unwrap();
    let dir = Scratch::new().unwrap();
    let w = &dir.0;
    replay_certificate(&dir, &proof).unwrap();
    assert_eq!(g.report().instructions.len(), 193);
    let caller = laser_emit_c::emit::emit_region_caller(&module, "limited", "solve").unwrap();
    let quick = laser_emit_c::emit::emit_region_caller(&module, "quick", "solve").unwrap();
    fs::write(w.join("quick.c"), &quick).unwrap();
    let prefix = test
        .driver
        .split_once("#ifdef CALLER\nextern uint64_t laser_probe")
        .unwrap()
        .0;
    let adapter = include_str!("caller_bench.c");
    fs::write(w.join("fixed.c"), format!("{prefix}\n{adapter}")).unwrap();
    fs::write(w.join("outer.c"), &caller).unwrap();
    let mut assembly = test.assembly.clone();
    let mut direct_hash = String::new();
    if handoff {
        let (same, leaf) = g.direct_caller("quick", LIMIT).unwrap();
        assert_eq!(same, proof);
        assert!(test.words.ends_with(&leaf.words));
        direct_hash = image_hash(&leaf);
        let (direct, _) = leaf
            .driver
            .split_once("#ifdef CALLER\nextern uint64_t laser_probe")
            .unwrap();
        fs::write(w.join("registers.c"), format!("{direct}\n{adapter}")).unwrap();
        fs::write(w.join("registers.s"), &leaf.assembly).unwrap();
        assembly = assembly
            .replace("_laser_trial", "_frame_trial")
            .replace("_trial_begin", "_frame_begin")
            .replace("_trial_end", "_frame_end");
    }
    fs::write(w.join("body.s"), assembly).unwrap();
    fs::write(w.join("solver.lsrm"), graph).unwrap();
    fs::write(w.join("limited.lsrk"), source).unwrap();
    fs::write(w.join("laser_rt.h"), laser_emit_c::LASER_RT_H).unwrap();
    let result = Command::new("python3")
        .current_dir(w)
        .args([
            "-B",
            path.join("caller_bench.py").to_str().unwrap(),
            &root,
            &csv,
        ])
        .args([
            image_hash(&test),
            blake3_hex(proof.as_bytes()),
            blake3_hex(caller.as_bytes()),
            blake3_hex(quick.as_bytes()),
            direct_hash,
        ])
        .status()
        .unwrap();
    assert!(result.success());
}

// @ref LLP 0047.002#revised-boundary — the machine variants only
// delete scans. The checked arbitrary-input K caller owns missing checks.
fn construction_source(geometry: bool, scratch: bool) -> (String, String) {
    let mut body = include_str!("solver_indexed.lsrm").to_owned();
    let mut source = include_str!("carry.lsrk").replace("@export_abi\npub fn solve", "fn solve");
    let mut checks = String::new();
    let validate = "  if not valid(graph:,edges:): return ALL\n";
    let clean = "    if (incoming[p]|after[p])!=0: return ALL\n";
    if !geometry {
        assert_eq!(source.matches(validate).count(), 1);
        source = source.replace(validate, "");
        checks.push_str(validate);
        let begin = body.find("    mov x9, #0\n    mov x10, #0").unwrap();
        let end = body.find("  clean:\n").unwrap();
        body.replace_range(begin..end, "");
    }
    if !scratch {
        assert_eq!(source.matches(clean).count(), 1);
        source = source.replace(clean, "");
        checks.push_str("  for p in 0..<n:\n");
        checks.push_str(clean);
        let begin = body.find("    movi v20.16b, #0").unwrap();
        let end = body.find("  ready:\n").unwrap();
        body.replace_range(
            begin..end,
            "    mov x9, #0
  scan:
    add x10, x3, x9, lsl #3
    ldp q4, q5, [x10]
    orr v2.16b, v2.16b, v4.16b
    orr v3.16b, v3.16b, v5.16b
    add x9, x9, #4
    cmp w9, w7
    b.ne scan

",
        );
    }
    let pass = include_str!("pass_limit.lsrk")
        .split_once("@export_abi\npub fn limited")
        .unwrap()
        .0;
    let (cap, quick) = include_str!("quick.lsrk")
        .split_once("@export_abi\npub fn quick")
        .unwrap();
    let (args, _) = quick.split_once("  let capped=").unwrap();
    source.push_str(&format!("\n{pass}{cap}fn quick{quick}\n@export_abi\npub fn checked{args}{checks}  return quick(graph:,edges:,defs:,uses:,edit incoming:,edit after:,limit:)\n"));
    (source, body)
}

#[test]
#[ignore = "requires the pinned Ibex3 source and Apple Arm64 tools"]
fn measured_construction() {
    let root = std::env::var("LASER_IBEX3").expect("LASER_IBEX3");
    let csv = std::env::var("LASER_PAIRS").expect("LASER_PAIRS");
    assert!(Path::new(&root).is_absolute() && Path::new(&csv).is_absolute());
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/ibex3/bytecode");
    let dir = Scratch::new().unwrap();
    let w = &dir.0;
    fs::write(w.join("laser_rt.h"), laser_emit_c::LASER_RT_H).unwrap();
    let mut python = Command::new("python3");
    python
        .current_dir(w)
        .arg("-B")
        .arg(path.join("construction.py"))
        .args([root, csv]);
    for (name, geometry, scratch) in [
        ("both", true, true),
        ("geometry", true, false),
        ("scratch", false, true),
        ("neither", false, false),
    ] {
        let (source, body) = construction_source(geometry, scratch);
        let (beam, _) = laser_syntax::compact::lower_selection(&source).unwrap();
        let module = laser_ir::elaborate_k("region", &beam, &[], None).0;
        let g = Region::parse(&module, &body).unwrap();
        let (proof, leaf) = g.direct_caller("quick", LIMIT).unwrap();
        let caller = laser_emit_c::emit::emit_region_caller(&module, "quick", "solve").unwrap();
        let (prefix, _) = leaf
            .driver
            .split_once("#ifdef CALLER\nextern uint64_t laser_probe")
            .unwrap();
        let adapter = include_str!("caller_bench.c");
        let write =
            |suffix: &str, data: &str| fs::write(w.join(format!("{name}{suffix}")), data).unwrap();
        write(".lsrk", &source);
        write(".lsrm", &body);
        write(".s", &leaf.assembly);
        write(".c", &format!("{prefix}\n{adapter}"));
        write("_outer.c", &caller);
        python.args([
            name.to_owned(),
            image_hash(&leaf),
            blake3_hex(proof.as_bytes()),
            blake3_hex(caller.as_bytes()),
        ]);
        eprintln!("{} {} words", name, g.report().instructions.len());
    }
    assert!(python.status().unwrap().success());
}
