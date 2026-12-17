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
