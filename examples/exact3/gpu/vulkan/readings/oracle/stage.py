def stage(crate):
    toml=crate/"Cargo.toml"
    cargo=toml.read_text()
    # Expose the same pinned unix operations to this isolated test on Darwin.
    platform=next(line for line in cargo.splitlines() if line.startswith("[target.") and "android" in line and "windows" not in line and "dev-dependencies" in line)
    toml.write_text(cargo.replace(platform,"[target.'cfg(unix)'.dev-dependencies]"))
    ex=crate/"examples/reading"
    runner=(ex/"run.rs").read_text()
    private=(ex/"private.rs").read_text()
    a=private.index("    if stat.st_uid")
    b=private.index("    Ok(opened)")
    checks=private[a:b]
    # The independent oracle uses the exact predicates and their error order.
    stock=checks.replace("rustix::process::geteuid().as_raw()","uid")
    body=Path("oracle/reading.in").read_text().replace("// CHECKS",stock)
    body+=runner[runner.index("fn spans("):runner.index("/// The first frame of 24 pipelines")]
    thermal=runner[runner.index("fn discard_warm("):runner.index("/// The frames of a measured block")]
    body+=thermal
    (ex/"private.rs").write_text(private[:a]+Path("oracle/stat.in").read_text()+private[b:]+body)
    tests=(crate/"tests/reading.rs").read_text()
    return tests[tests.index("#[path = "):]
