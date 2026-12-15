fn lo_workspace_samples() -> Vec<(Scope, Vec<String>, Option<PathBuf>)> {
    let mut cases = Vec::new();
    let mut add = |root: &str, args: &str, canon: Option<&str>, layout: u32| {
        let workspace = |manifest: &str, members: &[(&str, &str)]| Workspace {
            manifest: PathBuf::from(manifest),
            members: members
                .iter()
                .map(|(path, name)| (PathBuf::from(path), name.to_string()))
                .collect(),
            targets: vec![],
        };
        let game = || {
            workspace(
                "game/Cargo.toml",
                &[
                    ("game/a/Cargo.toml", "a"),
                    ("game/b/Cargo.toml", "b"),
                    ("game/./c//Cargo.toml", "c"),
                ],
            )
        };
        let gpu = || workspace("gpu/Cargo.toml", &[("gpu/d/Cargo.toml", "d")]);
        let mixed = || workspace("game/a/Cargo.toml", &[("game/z/Cargo.toml", "z")]);
        let workspaces = match layout {
            0 => vec![],
            1 => vec![game()],
            2 => vec![game(), gpu()],
            3 => vec![gpu(), game(), mixed()],
            4 => vec![mixed(), game()],
            6 => vec![workspace(
                "game/Cargo.toml",
                &[
                    ("game/0000000000000/Cargo.toml", "other"),
                    ("game/a/Cargo.toml", "a"),
                ],
            )],
            7 => vec![workspace(
                "game/Cargo.toml",
                &[("game/000000000000000000000/Cargo.toml", "other")],
            )],
            _ => vec![workspace("game/Cargo.toml", &[])],
        };
        cases.push((
            Scope {
                root: root.into(),
                workspaces,
            },
            args.split_ascii_whitespace().map(str::to_string).collect(),
            canon.map(PathBuf::from),
        ));
    };
    for package in ["a", "other"] {
        for layout in [6, 7] {
            add(
                "/r",
                &format!("--manifest-path game/a/Cargo.toml -p {package}"),
                Some("/r/game/a/Cargo.toml"),
                layout,
            );
        }
    }
    for root in ["/", "/r", "/tmp/d"] {
        for arg in [
            "",
            "--manifest-path",
            "--manifest-path=",
            "--manifest-path /game/Cargo.toml",
            "--manifest-path game",
            "--manifest-path ../game/Cargo.toml",
            "--manifest-path ./game/src/../Cargo.toml",
            "--manifest-path game/./Cargo.toml",
            "--manifest-path=game/Cargo.toml --manifest-path=gpu/Cargo.toml",
            "--manifest-path=game/Cargo.toml --manifest-path",
        ] {
            add(
                root,
                arg,
                Some(&format!(
                    "{}game/Cargo.toml",
                    if root == "/" { "/" } else { "/r/" }
                )),
                2,
            );
        }
    }
    for (name, file) in [
        ("game", "game"),
        ("gpu", "gpu"),
        ("game/a", "game/a"),
        ("game/b", "game/b"),
        ("game/c", "game/c"),
        ("gpu/d", "gpu/d"),
        ("game/z", "game/z"),
        ("game/a", "gpu/d"),
        ("other", "other"),
    ] {
        for pkg in [
            "",
            "-pa",
            "--package=b",
            "-p c",
            "--package d",
            "-pz",
            "-p=a -p b",
            "-pa -pd",
            "-pno",
            "--package=",
            "-p",
        ] {
            for mode in [2, 3, 4] {
                add(
                    "/r",
                    &format!("--manifest-path={name}/Cargo.toml {pkg}"),
                    Some(&format!("/r/{file}/Cargo.toml")),
                    mode,
                );
            }
        }
    }
    for path in [
        None,
        Some("/r/game/Cargo.toml"),
        Some("/x/game/Cargo.toml"),
        Some("/ra/game/Cargo.toml"),
        Some("/r- game/Cargo.toml"),
        Some("/rXgame/Cargo.toml"),
        Some("/r/game/cargo.toml"),
        Some("/r/gameX/Cargo.toml"),
    ] {
        for mode in [0, 1, 5] {
            add("/r", "--manifest-path game/Cargo.toml", path, mode);
        }
    }
    add(
        "/tmp/d",
        "--manifest-path game/Cargo.toml",
        Some("/tmp/d/game/Cargo.toml"),
        2,
    );
    add(
        "/tmp/d",
        "--manifest-path game/Cargo.toml",
        Some("/tmp/dgame/Cargo.toml"),
        2,
    );
    for name in ["game", "g", "a/b", "aXb", "0", ".name"] {
        let path = format!("{name}/Cargo.toml");
        for candidate in [
            "",
            "/",
            "/game/Cargo.toml",
            "a",
            "a/b/Cargo.toml",
            "g/Cargo.toml",
            "game/Cargo.toml/x",
            "game//Cargo.toml",
            "./game/Cargo.toml",
            "0/Cargo.toml",
            ".name/Cargo.toml",
            ".",
        ] {
            let item = Workspace {
                manifest: candidate.into(),
                members: BTreeMap::new(),
                targets: vec![],
            };
            let scope = Scope {
                root: "/r".into(),
                workspaces: vec![item],
            };
            cases.push((
                scope,
                vec![format!("--manifest-path={path}")],
                Some(PathBuf::from(format!("/r/{path}"))),
            ));
        }
    }
    cases
}
