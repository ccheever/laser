// Appended to the scratch bindings in the test build only.
type Site = (&'static str, &'static std::panic::Location<'static>);
fn key((name, loc): Site) -> String {
    format!(
        "{}@{}-{}",
        name,
        loc.file().rsplit('/').next().unwrap(),
        loc.line()
    )
}
fn skip(site: Site) -> bool {
    static FAULT: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    if let Some(target) = FAULT.get_or_init(|| std::env::var("PORT_SKIP").ok()) {
        if *target == key(site) {
            let dir = std::path::PathBuf::from(std::env::var_os("PORT_HITS").unwrap());
            std::fs::write(dir.join("skipped"), "").unwrap();
            return true;
        }
    }
    false
}
fn hit(site: Site) {
    use std::collections::{HashSet, hash_map::DefaultHasher};
    use std::hash::{Hash, Hasher};
    thread_local! {
        static SEEN: std::cell::RefCell<HashSet<Site>> = std::cell::RefCell::default();
    }
    if SEEN.with(|set| set.borrow_mut().insert(site)) {
        if std::env::var_os("PORT_SKIP").is_some() { return; }
        let dir = std::path::PathBuf::from(std::env::var_os("PORT_HITS").unwrap());
        let witness = format!(
            "{}\n{}\n{}\n",
            std::env::current_exe().unwrap().display(),
            std::env::current_dir().unwrap().display(),
            std::thread::current().name().unwrap()
        );
        let folder = dir.join(key(site));
        std::fs::create_dir_all(&folder).unwrap();
        let mut hash = DefaultHasher::new();
        witness.hash(&mut hash);
        let file = folder.join(hash.finish().to_string());
        match std::fs::File::create_new(file) {
            Ok(mut f) => std::io::Write::write_all(&mut f, witness.as_bytes()).unwrap(),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => (),
            Err(e) => panic!("{e}"),
        }
    }
}
