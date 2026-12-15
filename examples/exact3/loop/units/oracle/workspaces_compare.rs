pub(super) fn lo_workspace_compare() -> usize {
    let mut seed = 0x9cad7218u64;
    for n in 0..1_000_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let a = ((seed >> 24) % 22) as usize;
        let b = ((seed >> 45) % 22) as usize;
        let root = if n % 9 == 0 {
            PathBuf::from("/")
        } else {
            format!("/checkout{n}").into()
        };
        let mut original = None;
        for reference in [true, false] {
            let mut paths = Vec::new();
            let mut commands = Vec::new();
            let mut next = [a, b].into_iter();
            let resolve = |p: &Path| {
                paths.push(p.to_path_buf());
                lo_workspace_resolution(p, next.next().unwrap())
            };
            let load = |args: &[&str]| {
                commands.push(args.join("\0"));
                let kind = if args[8] == "game/Cargo.toml" { a } else { b };
                lo_workspace_load(kind).map(|_| args[8].to_string())
            };
            let result = if reference {
                lo_workspace_original(&root, resolve, load)
            } else {
                lo_workspace_driver(&root, resolve, load)
            };
            let sample = (paths, commands, result);
            if reference {
                original = Some(sample);
            } else {
                assert_eq!(original, Some(sample));
            }
        }
    }
    1_000_000
}
