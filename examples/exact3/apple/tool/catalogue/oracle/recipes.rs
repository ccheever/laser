// Reuse the configured build's argument list without compiling that app.
fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|v| v.to_string()).collect()
}

fn recipe_cases() {
    let manifest = Path::new("workspace with spaces/Cargo.toml");
    let own = Path::new("target/build-seed/own");
    let outside = Path::new("target/build-seed/outside");
    let host = "aarch64-apple-darwin";
    include!("at_catalogue_seed.in");
    let valid = ["-p", "exact-my-lib", "--target", "ios-arm", "--target-dir", "dir"];
    for prefix in 0..=valid.len() {
        recipe_input("workspace", strings(&valid[..prefix]));
    }
    for (base, target, dir) in [
        ("", "", ""), ("", "ios", "d/"), ("/", "ios", "d"), ("/a/", "t/", "/abs/"),
        ("/a", "/t", "x"), ("a//", "t//", "x//"), ("a", "", "x"),
        ("b", "x", ""), ("β/🪴", "ios/32", "خ"), ("/a/", "/", "//dir"),
        ("a", ".", "../"), ("/a/", "x", "//"), ("a/", "x", "."),
    ] {
        recipe_input(base,strings(&["-p","a-b--c","--target",target,"--target-dir",dir]));
    }
    for args in [
        vec!["--"], vec!["--config"], vec!["--config", "--"],
        vec!["--config="], vec!["--config=a", "--config", "b", "--config=c=d"],
        vec!["--config","--config","one","--","--config","two"],
        vec!["--config","--config=value"], vec!["--config", "", "--config", ""],
        vec!["--config","--","-p","p","--target","t","--target-dir","d"],
        vec!["--config=first","--","--config=last","--","--config"],
        vec!["--configs=a","--Config","--confi","--configX","--target=x","-pp"],
        vec!["--target-dir","d","--target","t","-p",""],
        vec!["-p","a","-p","b","--target","first","--target","second","--target-dir","d","--target-dir","e"],
        vec!["-p","--target","--target-dir","v"], vec!["--target-dir","p","--target","-p"],
        vec!["-p","a-🍊","--target","x","--target-dir","ab","--config=debug\0opt"],
        vec!["--cfg", "xyz", "--config=a\nb", "--config", "目录", "--", "-p", "pkg"],
        vec!["--target-dir","a","-p","p","--target"], vec!["-p","--","--target-dir","xyz"],
    ] {
        recipe_input("work",strings(&args));
    }
}

fn recipe_input(workspace: &str, raw: Vec<String>) {
    // Give even empty strings distinct addresses so the oracle can
    // locate returned borrows without comparing their contents.
    let args:Vec<_>=raw.into_iter().map(|s| {
        let mut owned=String::with_capacity(s.len()+1);
        owned.push_str(&s);
        owned
    }).collect();
    let mut data=Vec::new();
    let mut cuts=vec![0u32];
    for a in &args {
        data.extend_from_slice(a.as_bytes());
        cuts.push(data.len() as u32);
    }
    let (fields, directory, archive)=evaluate(Path::new(workspace), &args, &data, &cuts);
    println!("{}",json!({"workspace":workspace,"argv":args,"fields":fields,
                         "directory":directory,"archive":archive}));
}
