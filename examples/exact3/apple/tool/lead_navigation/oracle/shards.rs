// Read the current test binary's list in the same order as the original harness.
mod shard_list {
    use super::*;
    pub fn assert_ignored_shards(_: &Path, prefix:&str, except:&[&str]) {
        let listing=std::process::Command::new(std::env::var_os("NAV_LIST").unwrap())
            .args(["--ignored","--list","--format","terse"]).output().unwrap();
        assert!(listing.status.success());
        let names=String::from_utf8(listing.stdout).unwrap();
        let mut expected:Vec<String>=names.lines().filter_map(|line|line.strip_suffix(": test").map(str::to_owned)).collect();
        let all=expected.clone();
        // RETAIN
        emit(json!(["shards",prefix,except,all,expected]));
    }
}
