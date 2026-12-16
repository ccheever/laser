mod live {
    use std::sync::Arc;
    include!("storage.rs");
    pub fn check(rows: &[super::Row], next: &[super::Row], compare: bool, related: bool,
        expected: [u64; 7]) {
        let mut installed = EditScripts::default();
        for &(name, parts, keys) in rows { installed.route(name, parts, keys); }
        let mut candidate = if !compare {
            EditScripts::default()
        } else if related {
            installed.against()
        } else {
            EditScripts::default().against()
        };
        for &(name, parts, keys) in next { candidate.route(name, parts, keys); }
        let (a,b,c) = installed.work();
        let (d,e,f) = candidate.work();
        let matched = installed.matches(&candidate);
        assert_eq!([a,b,c,d,e,f,matched as usize].map(|x|x as u64), expected);
        let copy = candidate.clone();
        assert_eq!(copy.work(), candidate.work());
        assert_eq!(installed.matches(&copy), matched);
        let mut fork = installed.clone();
        let prior = fork.work();
        fork.route("other", ["test";5], Some(false));
        assert_eq!(installed.work(), prior);
        assert!(!fork.matches(&installed));
        assert!(!fork.matches(&candidate));
    }
}
