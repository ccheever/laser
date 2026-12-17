// @ref LLP 0046.044.004#comparison-design — one fixed test, no export
// command. Test inputs, objects and executables stay in private scratch.
#[test]
#[ignore = "requires the pinned Ibex3 source and Apple Arm64 tools"]
fn measured_region_caller() {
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
    fs::write(w.join("body.s"), &test.assembly).unwrap();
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
        ])
        .status()
        .unwrap();
    assert!(result.success());
}
