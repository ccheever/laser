pub fn count_paths(status: &[u8], diff: &[u8]) -> (usize, Vec<u32>, Vec<u8>) {
    let size = status.len() + diff.len();
    let mut text = vec![0; size];
    let mut slots = vec![0; 4 + size / 4];
    loop {
        let count = k::xcli_changed(status, diff, &mut slots, &mut text).unwrap();
        if count >= 0 {
            return (count as usize, slots, text);
        }
        slots.resize(slots.len() * 2, 0);
        text.resize(text.len() * 2, 0);
    }
}
fn local_git_changed_file_count(project_dir: &Path, base_head: Option<&str>) -> usize {
    let command = |args: &[&str]| {
        Command::new("git")
            .args(args)
            .current_dir(project_dir)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| o.stdout)
            .unwrap_or_default()
    };
    let mut root = false;
    let (mut status, mut diff) = (vec![], vec![]);
    let mut op = 0;
    loop {
        op = k::xcli_git_query(op, root, base_head.is_some()).unwrap();
        match op {
            1 => root = git_toplevel(project_dir).is_some(),
            2 => status = command(&["status", "--porcelain=v1", "-z", "--", "."]),
            3 => {
                diff = command(&[
                    "diff",
                    "--name-only",
                    "-z",
                    base_head.unwrap(),
                    "HEAD",
                    "--",
                    ".",
                ])
            }
            4 => return count_paths(&status, &diff).0,
            5 => return 0,
            _ => panic!("invalid Git request"),
        }
    }
}
