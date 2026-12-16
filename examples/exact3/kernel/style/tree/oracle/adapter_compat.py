"""Match the landed environment call sites to the one-argument calc projection."""
def bridge(dest):
    root = dest/"kernel/style/src/style"
    if "fn flattened(n: &Node)" not in (root/"calc/bridge.rs").read_text():
        return
    # The cell adapter has already obtained a resolved comparison. The
    # environment reader requests the original expression's dependencies.
    for name, old, new in [
        ("env.rs", "bridge::flattened(n, None)", "bridge::flattened(n)"),
        ("cells.rs", 'expect("resolved comparison tree"),\n                Some(env),',
                     'expect("resolved comparison tree"),'),
    ]:
        path = root/name
        text = path.read_text()
        if old in text:
            assert text.count(old)==1
            path.write_text(text.replace(old,new))
