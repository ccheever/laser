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

// @ref LLP 0046.040.002.000#review-revision — the public caller
// validates before sharing its graph with the pass cap and the solver.
fn validated_source(repeat: bool) -> (String, String) {
    let (source, body) = construction_source(repeat, true);
    let mut k = String::new();
    for line in source.lines() {
        // pass_limit becomes a private consumer of an ordered partition.
        if matches!(
            line,
            "  var prev:u32=0"
                | "    prev=stop"
                | "  if prev!=edges.len: return limit"
                | "    if start!=prev or stop<start or stop>edges.len or (stop&1)!=0: return limit"
        ) {
            continue;
        }
        if line.starts_with("// Count every row") || line.starts_with("// defer to solve") {
            continue;
        }
        if line.starts_with("pub fn pass_limit(") {
            assert!(k.ends_with("@export_abi\n"));
            k.truncate(k.len() - "@export_abi\n".len());
            k.push_str(&line[4..]);
        } else {
            k.push_str(line);
        }
        k.push('\n');
        if line.starts_with("pub fn pass_limit(")
            || line.starts_with("fn affordable(")
            || line.starts_with("fn quick(")
            || (!repeat && line.starts_with("fn solve("))
        {
            k.push_str("  validated valid(graph:,edges:)\n");
        }
    }
    if repeat {
        k = k.replace(
            "  return quick(",
            "  if not valid(graph:,edges:): return ALL\n  return quick(",
        );
    }
    assert_eq!(
        k.matches("  if not valid(graph:,edges:)").count(),
        1 + usize::from(repeat)
    );
    // One check belongs to the caller and any second one belongs
    // to the solver. Ensure the control keeps two distinct consumers.
    let (helpers, entry) = k.split_once("pub fn checked(").unwrap();
    assert_eq!(entry.matches("if not valid(graph:,edges:)").count(), 1);
    let (_, solve) = helpers.split_once("fn solve(").unwrap();
    assert_eq!(
        solve
            .split_once("fn pass_limit(")
            .unwrap()
            .0
            .matches("if not valid(graph:,edges:)")
            .count(),
        usize::from(repeat)
    );
    (k, body)
}

// @ref LLP 0047.010.002#what-it-cost — same control bodies in
// the full replay and the timed experiment.
fn update_controls() -> (String, String) {
    let body = include_str!("conditional.lsrm");
    let (before, rest) = body
        .split_once("    orr v20.16b, v18.16b, v19.16b\n")
        .unwrap();
    let delayed = format!("{before}{}", rest.split_once("  save:\n").unwrap().1);
    let always = body.replace("b.ne latch", "b.ne save");
    (delayed, always)
}

#[test]
#[ignore = "requires the pinned Ibex3 source and Apple Arm64 tools"]
fn measured_construction() {
    let fields_arg = std::env::var("LASER_ENTRY_FIELDS");
    // @ref LLP 0047.010.002#revision — compare each listing to
    // the immediately preceding schedule with the same writer.
    let events = fields_arg.as_deref() == Ok("adjacent_events");
    let listings = match fields_arg.as_deref() {
        Ok("adjacent" | "adjacent_events") => Some(("adjacent", "wide")),
        Ok("adjacent_skip") => Some(("adjacent_skip", "adjacent")),
        Ok("placed") => Some(("placed", "adjacent")),
        Ok("outlined") => Some(("outlined", "placed")),
        Ok("shared_handler") => Some(("shared_handler", "placed")),
        Ok("reordered") => Some(("reordered", "adjacent")),
        Ok("conditional") => Some(("conditional", "reordered")),
        Ok("delayed") => Some(("delayed", "reordered")),
        Ok("compare_writes") => Some(("conditional", "always")),
        _ => None,
    };
    let adjacent = listings.is_some();
    let family = adjacent || fields_arg.as_deref() == Ok("packed");
    let mut units = None;
    let root = std::env::var("LASER_IBEX3").expect("LASER_IBEX3");
    let csv = std::env::var("LASER_PAIRS").expect("LASER_PAIRS");
    assert!(Path::new(&root).is_absolute() && Path::new(&csv).is_absolute());
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/ibex3/bytecode");
    let dir = Scratch::new().unwrap();
    let w = &dir.0;
    fs::write(w.join("laser_rt.h"), laser_emit_c::LASER_RT_H).unwrap();
    let fields = std::env::var_os("LASER_ENTRY_FIELDS").is_some();
    let mut python = Command::new("python3");
    python
        .current_dir(w)
        .arg("-B")
        .arg(path.join(if fields {
            "borrowed.py"
        } else {
            "construction.py"
        }))
        .args([root, csv]);
    let mut arms = vec![
        ("both", true, true),
        ("geometry", true, false),
        ("scratch", false, true),
        ("neither", false, false),
    ];
    if fields {
        fs::write(w.join("view.lsrk"), view_source()).unwrap();
        python.arg("fields");
        arms = vec![
            ("prior", false, true),
            ("scanned", false, true),
            ("loaded", false, true),
        ];
        if std::env::var("LASER_ENTRY_FIELDS").as_deref() == Ok("writer") {
            arms = vec![("authored", false, true)];
        } else if adjacent {
            arms = vec![("authored", false, true), ("incumbent", false, true)];
        } else if family {
            arms = vec![("authored", false, true), ("packed", false, true)];
        } else if std::env::var("LASER_ENTRY_FIELDS").as_deref() == Ok("reuse") {
            arms.extend([("walked", false, true), ("reused", false, true)]);
        }
    } else if std::env::var_os("LASER_VALIDATED").is_some() {
        arms.extend([("shared", false, true), ("repeat", true, true)]);
    }
    for (name, geometry, scratch) in arms {
        let listing = listings.map(|(right, left)| if name == "authored" { right } else { left });
        let (source, body, entry) = if fields {
            let (s, mut b) = validated_source(false);
            if name != "prior" {
                b = b.replace("  returns x10", "  check fields\n  returns x10");
            }
            if matches!(name, "walked" | "reused" | "authored" | "incumbent") {
                b = b.replace("  check fields", "  reuse fields");
            }
            if matches!(name, "loaded" | "reused" | "authored" | "incumbent") {
                for r in ["w11", "w12"] {
                    let checks = format!(
                        "    tbnz {r}, #0, invalid\n    tbnz {r}, #1, invalid\n    cmp {r}, w7\n    b.hs invalid\n"
                    );
                    b = b.replacen(&checks, "", 1);
                }
            }
            let mut s = if family || name == "authored" {
                view_source().replace(" or next>edges.len", "").replace(
                    "while end-k>=2:\n    invariant k<=end",
                    "while edges.len-k>=2:\n    invariant k<=edges.len",
                )
            } else {
                s
            };
            if family {
                s = family_source(&s, adjacent);
            }
            if let Some(stem) = listing.filter(|s| *s != "wide") {
                b = match stem {
                    "delayed" => update_controls().0,
                    "always" => update_controls().1,
                    _ => fs::read_to_string(path.join(format!("{stem}.lsrm"))).unwrap(),
                };
                if events {
                    b = event_tests::asserted(&b);
                }
            }
            if name == "incumbent" {
                b = b.replace("arm64 solve:", "arm64 thin:");
                (s, b, "checked_low")
            } else if name == "packed" {
                b = include_str!("packed.lsrm").replace("arm64 solve:", "arm64 thin:");
                (s, b, "checked_low")
            } else {
                (s, b, "checked")
            }
        } else if matches!(name, "shared" | "repeat") {
            let (s, b) = validated_source(geometry);
            (s, b, "checked")
        } else {
            let (s, b) = construction_source(geometry, scratch);
            (s, b, "quick")
        };
        let (beam, _) = laser_syntax::compact::lower_selection(&source).unwrap();
        let module = laser_ir::elaborate_k("region", &beam, &[], None).0;
        assert!(!module.has_errors(), "{:?}", module.diagnostics);
        let g = Region::parse(&module, &body).unwrap();
        if name == "packed" {
            assert!(
                Region::parse(
                    &module,
                    &body.replace("before_store scan", "before_store invalid")
                )
                .err()
                .unwrap()
                .contains("can precede invalid")
            );
            for reg in ["x13", "x14"] {
                let wrong = body.replace("q0 at commit", &format!("q0, {reg} at commit"));
                assert!(
                    Region::parse(&module, &wrong)
                        .err()
                        .unwrap()
                        .contains("live at commit")
                );
            }
        }
        if fields {
            assert_eq!(
                g.report().instructions.len(),
                if let Some(stem) = listing {
                    match stem {
                        "adjacent_skip" => 150,
                        "adjacent" | "placed" => 141,
                        "outlined" => 145,
                        "shared_handler" => 173,
                        "reordered" | "delayed" => 137,
                        "conditional" | "always" => 144,
                        "wide" => 143,
                        _ => unreachable!(),
                    }
                } else if name == "packed" {
                    105
                } else if matches!(name, "loaded" | "reused" | "authored" | "incumbent") {
                    143
                } else {
                    151
                }
            );
        }
        let (mut proof, leaf) = g.direct_caller(entry, LIMIT).unwrap();
        if events && name == "authored" {
            let contract = g.event_contract().expect("missing memory observations");
            assert_eq!(
                contract.reads,
                [23, 24, 25, 47, 50, 51, 52, 64, 88, 95, 127, 132]
            );
            assert_eq!(contract.writes, [67, 68]);
            assert_eq!(contract.order, [67, 68]);
            assert!(contract.unclaimed.is_empty());
            proof.push_str(&contract.conclusion);
        } else {
            assert!(g.event_contract().is_none());
        }
        if let Some(stem) = listing {
            let expected = match stem {
                "wide" => "64b2d015c9276a48587a04cf72501766231163aca9d0daf041fda0c58027cf36",
                "adjacent_skip" => {
                    "6bb9aad9a98c25f053888c0f00ddf3b7475873f207b0fc3dde7b3edc78f14ed7"
                }
                "shared_handler" => {
                    "82742f7b09f9ef277cdd1c2ed0283f99ddbaed083c4ba24700ac017974b09268"
                }
                "outlined" => "44fd052c72a19427be2b5353a400d30b8198e893d305f4fbff3e6712ff0cab7b",
                "placed" => "c420144f35709587e49c865d39da9286212460f17d9c299231353a47017e5d3e",
                "adjacent" => "9b2fc313353d94a33b7e2926ff6c7ea8944cb70e3dd14ecdc3a16e9b3cde0524",
                "reordered" => "2ce4b5373f0b419236942256964dc72f2c528db0b425e1cb5be25ae66315cf5a",
                "delayed" => "10862f03416b7ea6ed38776665445d3bcdaffb52c0f5cb672978c8b636a78ff5",
                "always" => "7430b7f14f53368523d421fb4faf1e63e10dc3bfb0807c8ecb9360df55881f61",
                "conditional" => "5e084f5ebdfed716a5eb56f33c71044b0727882d90f2704ecfa8ce8f67ec379e",
                _ => unreachable!(),
            };
            assert_eq!(image_hash(&leaf), expected);
        }
        let caller =
            laser_emit_c::emit::emit_field_caller(&module, entry, g.name(), g.field_plan())
                .unwrap();
        let link = field_link(&leaf, &caller).unwrap();
        if g.field_plan().is_some() {
            assert!(!leaf.driver.contains("uint32_t field;"));
            assert!(caller.contains("laser_covered"));
            assert!(!link.is_empty());
        }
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
        write(".c", &format!("{link}{prefix}\n{adapter}"));
        if family {
            let pair = units.get_or_insert_with(|| {
                let (c, rs) = family_units(&module);
                fs::write(w.join("family.in"), rs).unwrap();
                c
            });
            let paired = &pair[usize::from(name != "authored")];
            assert!(paired.starts_with(&caller));
            assert!(!pair[usize::from(name == "authored")].starts_with(&caller));
            write("_outer.c", &format!("{link}{paired}"));
        } else if name == "authored" {
            // @ref LLP 0046.044.008#revision — only the private
            // timing link gets these two additional binding fragments.
            let (paired, rust) = laser_emit_c::emit_writer_trial(
                &module,
                entry,
                "quick",
                "solve",
                g.field_plan().unwrap(),
            )
            .unwrap();
            assert!(paired.starts_with(&caller));
            write("_writer.in", &rust);
            write("_outer.c", &format!("{link}{paired}"));
        } else {
            write("_outer.c", &format!("{link}{caller}"));
        }
        if let Some(role) = listing {
            eprintln!("{name} = {role}, direct BLAKE3 {}", image_hash(&leaf));
        }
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

// @ref LLP 0046.040.002.001#revised-boundary — use the exact same
// checked boundary and portable implementation as the Arm64 trial.

#[test]
#[ignore = "requires the pinned Ibex3 source and Apple Arm64 tools"]
fn measured_borrowed_view() {
    time_views(false)
}

#[test]
#[ignore = "requires the pinned Ibex3 source and Apple Arm64 tools"]
fn measured_checked_writer() {
    time_views(true)
}

fn time_views(writer: bool) {
    let root = std::env::var("LASER_IBEX3").expect("LASER_IBEX3");
    let csv = std::env::var("LASER_PAIRS").expect("LASER_PAIRS");
    assert!(Path::new(&root).is_absolute() && Path::new(&csv).is_absolute());
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/ibex3/bytecode");
    let source = view_source();
    let dir = Scratch::new().unwrap();
    fs::write(dir.0.join("view.lsrk"), source).unwrap();
    let mut trial = Command::new("python3");
    trial
        .current_dir(&dir.0)
        .arg("-B")
        .arg(path.join("borrowed.py"))
        .args([root, csv]);
    if writer {
        trial.arg("writer");
    }
    let result = trial.status().unwrap();
    assert!(result.success());
}

fn view_source() -> String {
    let (mut source, _) = validated_source(false);
    for f in ["solve", "pass_limit", "quick"] {
        let tag = format!("\nfn {f}(");
        assert_eq!(source.matches(&tag).count(), 1);
        source = source.replace(&tag, &format!("\n@view_method{tag}"));
    }
    source
}

// @ref LLP 0046.044.010#revision — both checked callers share
// validation, never scratch, side-column sizes or pass budgets.
fn family_source(wide: &str, adjacent: bool) -> String {
    let size = "let n=graph.len\n  if defs.len";
    let methods = &wide[wide.find("@view_method\nfn quick(").unwrap()..];
    assert_eq!(methods.matches(size).count(), 2);
    // @ref LLP 0048.002#fourth-trial — for this comparison both
    // methods have the same portable body, widths, cap and validator.
    let (low, shape) = if adjacent {
        let (_, rest) = wide.split_once("@view_method\nfn solve(").unwrap();
        let (body, _) = rest.split_once("@view_method\nfn pass_limit(").unwrap();
        (format!("fn thin({body}"), size)
    } else {
        (
            include_str!("packed.lsrk").replacen("fn solve(", "fn thin(", 1),
            "let n=graph.len>>2\n  if defs.len",
        )
    };
    let entries = methods
        .replace(size, shape)
        .replace("quick(", "compact(")
        .replace("solve(", "thin(")
        .replace("checked(", "checked_low(");
    format!("{wide}\n@view_method\n{low}\n{entries}")
}

fn family_units(m: &laser_ir::IrModule) -> (Vec<String>, String) {
    use laser_emit_c::{WriterMember, emit_writer_family};
    let plan = |name| {
        laser_ir::columns::plan(m, m.functions.iter().find(|f| f.name == name).unwrap()).unwrap()
    };
    let wide = plan("solve");
    let low = plan("thin");
    let a = WriterMember {
        caller: "checked",
        entry: "quick",
        region: "solve",
        plan: &wide,
    };
    let b = WriterMember {
        caller: "checked_low",
        entry: "compact",
        region: "thin",
        plan: &low,
    };
    emit_writer_family(m, &[a, b]).unwrap()
}
