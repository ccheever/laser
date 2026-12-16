// Runs only in the extra integration target built in scratch.
use std::io::Write;

fn record(tag: &str, data: &[u8], argument: &[u8], result: i64) {
    let mut out = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(std::env::var_os("AH_QUERIES").unwrap())
        .unwrap();
    let thread = std::thread::current();
    let case = thread.name().unwrap();
    writeln!(
        out,
        "{case} {tag} {} {} {result}",
        data.len(),
        argument.len()
    )
    .unwrap();
    out.write_all(data).unwrap();
    out.write_all(argument).unwrap();
}

trait Observe {
    fn lookup(&self, needle: &str) -> Option<usize>;
    fn has(&self, needle: &str) -> bool;
    fn line_count(&self) -> usize;
}

impl Observe for str {
    fn lookup(&self, needle: &str) -> Option<usize> {
        let found = self.find(needle);
        record(
            "find",
            self.as_bytes(),
            needle.as_bytes(),
            found.map_or(-1, |n| n as i64),
        );
        found
    }

    fn has(&self, needle: &str) -> bool {
        let found = self.contains(needle);
        record(
            "contains",
            self.as_bytes(),
            needle.as_bytes(),
            i64::from(found),
        );
        found
    }

    fn line_count(&self) -> usize {
        let count = self.lines().count();
        record("lines", self.as_bytes(), &[], count as i64);
        count
    }
}

fn probe_path(path: std::path::PathBuf) -> bool {
    let found = path.is_file();
    let mut names = std::fs::read_dir(path.parent().unwrap())
        .unwrap()
        .map(Result::unwrap)
        .filter(|e| e.path().is_file())
        .map(|e| e.file_name().into_string().unwrap())
        .collect::<Vec<_>>();
    names.sort();
    let name = path.file_name().unwrap().to_str().unwrap();
    record(
        "contains",
        format!("\n{}\n", names.join("\n")).as_bytes(),
        format!("\n{name}\n").as_bytes(),
        i64::from(found),
    );
    found
}

// Match the core-link tier2 projection. Lend original expression bytes,
// node types, binding kinds, IDs and string boundaries in table order.
fn observe_plan(p: &exact_plan::Plan) {
    let mut rows = vec![p.strings.len() as u32, p.nodes.len() as u32, 0];
    let mut pool = Vec::new();
    for s in p.strings.iter() {
        pool.extend_from_slice(s.as_bytes());
        rows.push(pool.len() as u32);
    }
    for n in p.nodes.iter() {
        rows.extend([n.node_type as u32, 0, n.bindings.len]);
        for id in n.bindings.iter() {
            let b = p.binding(id);
            let start = pool.len() as u32;
            pool.extend_from_slice(p.code(b.expr));
            rows.extend([b.kind as u32, b.id as u32, start, pool.len() as u32]);
        }
    }
    let missing = exact_core_link::dynamic(exact_core_plan::StyleColumn::Web)
        .admit(p)
        .unwrap()
        .missing;
    let flags = [
        exact_core_link::plan_uses_video(p),
        exact_core_link::plan_uses_vectors(p),
        exact_core_link::plan_uses_hrefs(p),
        exact_core_link::plan_uses_standalone_translate(p),
        missing.contains_key("node.Audio"),
        missing.contains_key("value.prop.controls"),
    ];
    let bits = flags
        .iter()
        .enumerate()
        .fold(0, |v, (i, b)| v | (i64::from(*b) << i));
    let bytes = rows
        .into_iter()
        .flat_map(u32::to_le_bytes)
        .collect::<Vec<_>>();
    record("plan", &bytes, &pool, bits);
}

macro_rules! compiled {
    ($src:expr $(,)?) => {
        contract::compile($src).inspect(observe_plan)
    };
}
