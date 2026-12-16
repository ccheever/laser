use std::{fs, process::Command};
pub fn cases() {
    let p = contract::compile("component App:\n  view:\n    text \"Hello\"\n").unwrap();
    fs::write("app.plan", p.encode()).unwrap();
    let mut fonts = p.clone();
    fonts.stacks.resize(
        8,
        exact_plan::StacksRow {
            members: Default::default(),
        },
    );
    let start = fonts.stack_members.len() as u32;
    fonts.stack_members.push(exact_plan::StackMembersRow {
        kind: exact_plan::StackMemberKind::ALL[1],
        family: None,
    });
    fonts.stacks.push(exact_plan::StacksRow {
        members: exact_plan::StackMembersRange { start, len: 1 },
    });
    fs::write("fonts.plan", fonts.encode()).unwrap();
    let headline = contract::compile(
        "component App\n  view\n    text \"Balanced headline\" text-wrap=\"balance\"\n",
    )
    .unwrap();
    fs::write("headline.plan", headline.encode()).unwrap();
    let gradient=contract::compile("component App:\n  view:\n    view width=80 height=40 background-image=\"linear-gradient(to top right, white, transparent)\"\n").unwrap();
    fs::write("gradient.plan", gradient.encode()).unwrap();
    fs::write("corrupt.plan", b"bad").unwrap();
    let copy=contract::compile("component App:\n  action copy:\n    copyText(\"hi\")\n  view:\n    button \"Copy\" press=copy\n").unwrap();
    fs::write("copy.plan", copy.encode()).unwrap();
    fs::write("app.json", br#"{"grants":["clipboard.write"]}"#).unwrap();
    let queries = [
        "--has-images",
        "--has-clock",
        "--has-video",
        "--has-transforms",
        "--has-layout-motion",
        "--has-clipboard-writer=app.json",
        "--has-hrefs",
        "--has-app-sources",
        "--has-vectors",
        "--has-fonts",
        "--has-font-typography",
        "--has-color-scheme",
        "--has-accent-color",
        "--has-colour-roles",
        "--has-dialogs",
        "--has-paragraphs",
        "--has-routes",
        "--has-tier2",
        "--tier2-text",
    ];
    let mut runs = vec![
        vec!["--font-stacks", "fonts.plan", "result"],
        vec!["--tier2-text", "headline.plan"],
        vec!["gradient.plan", "result"],
        vec![],
        vec!["app.plan"],
        vec!["--has-images", "absent.plan"],
        vec!["--has-images", "corrupt.plan"],
        vec!["--has-", "app.plan"],
        vec!["--has-clipboard-writer=", "app.plan"],
        vec!["--has-unknown", "app.plan"],
        vec!["--has-images", "--bad", "app.plan"],
        vec!["--has-clipboard-writer=app.json", "copy.plan"],
        vec!["--has-clipboard-writer=absent.json", "copy.plan"],
        vec!["--font-stacks", "app.plan", "result"],
        vec!["--font-stacks", "result"],
        vec!["--font-stacks", "-", "--HAS-IMAGES", "--tier2-text"],
        vec!["--font-stacks", "fonts.plan", "result", "--images"],
        vec!["--font-stacks", "app.plan", "result", "--tier2", "--images"],
        vec!["app.plan", "missing-dir/result"],
        vec!["--tier2-text", "--has-clock", "app.plan"],
    ];
    for n in [2, 3, 5] {
        let name = match n {
            2 => "shared2.plan",
            3 => "shared3.plan",
            _ => "shared5.plan",
        };
        fs::write(name, super::shared_bindings::plan(n).encode()).unwrap();
        runs.push(vec!["--has-tier2", name]);
        runs.push(vec!["--tier2-text", name]);
    }
    let mut all = queries.to_vec();
    all.push("app.plan");
    runs.push(all);
    for q in queries {
        runs.push(vec![q, "app.plan"]);
    }
    for mask in 0..8 {
        let mut args = vec!["app.plan", "result", "--ignored"];
        for (i, flag) in ["--images", "--tier2", "--app-module-development"]
            .iter()
            .enumerate()
        {
            if mask & (1 << i) != 0 {
                args.push(flag);
            }
        }
        runs.push(args);
    }
    for args in runs {
        let _ = fs::remove_file("result");
        let output = Command::new("./stock").args(&args).output().unwrap();
        let file = fs::read("result").ok();
        let stdout = String::from_utf8(output.stdout).unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        let ids = args
            .iter()
            .map(|q| {
                queries
                    .iter()
                    .position(|s| s == q)
                    .map(|i| i + 20)
                    .or_else(|| q.starts_with("--has-clipboard-writer=").then_some(25))
            })
            .collect::<Vec<_>>();
        println!(
            "{}",
            serde_json::json!([
                "cli",
                args,
                ids,
                output.status.code().unwrap(),
                stdout,
                stderr,
                file.map(|v| v.len())
            ])
        );
    }
}
