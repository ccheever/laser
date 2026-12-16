// Supply the subset of the runner interface read by the pinned test helpers.
// Their unmodified Rust bodies are staged from tests/vnext/main.rs.
include!("abi/fixture.rs");
type Value = ();
enum DataError {
    Unavailable(String),
}
trait DataSource {
    fn query(&mut self, source: &str, args: &[Value]) -> Result<Value, DataError>;
}
mod exact_runner {
    pub type ViewId = u32;
}
enum PropId {
    Text,
}
struct Props(Option<&'static str>);
impl Props {
    fn str(&self, _: PropId) -> Option<&str> {
        self.0
    }
}
struct Node {
    id: u32,
    props: Props,
    children: Vec<usize>,
}
impl Node {
    fn children(&self) -> &[usize] {
        &self.children
    }
}
struct Runner<S> {
    nodes: Vec<Node>,
    _source: S,
}
impl<S> Runner<S> {
    fn kernel(&self) -> &Self {
        self
    }
    fn find_by_test_id(&self, _: &str) -> Vec<usize> {
        (0..self.nodes.len()).collect()
    }
    fn node_by_key(&self, id: usize) -> Option<&Node> {
        self.nodes.get(id)
    }
    fn node(&self, id: usize) -> Option<&Node> {
        self.nodes.get(id)
    }
}
include!("fixture_reference.rs");

fn main() {
    let mut seed = 0x1259_1261u32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    let pool = [
        None,
        Some(""),
        Some("β"),
        Some("\0"),
        Some("🎠"),
        Some("a\nb"),
        Some("e\u{301}"),
        Some("hello"),
    ];
    let mut runner = Runner {
        nodes: vec![],
        _source: EmptySource,
    };
    let mut calls = [0u64; 3];
    let mut data = Vec::new();
    let mut ranges = Vec::new();
    let mut ids = Vec::new();
    let mut dst = [0u8; 128];
    for i in 0..1_000_000 {
        runner.nodes.clear();
        ids.clear();
        data.clear();
        ranges.clear();
        let n = 1 + usize::try_from(next() % 12).unwrap();
        for j in 0..n {
            let field = pool[usize::try_from(next() % 8).unwrap()];
            let id = next();
            runner.nodes.push(Node {
                id,
                props: Props(field),
                children: if j == 0 { (1..n).collect() } else { vec![] },
            });
            ids.push(id);
            if let Some(s) = field {
                let start = u32::try_from(data.len()).unwrap();
                data.extend_from_slice(s.as_bytes());
                ranges.extend([start, u32::try_from(data.len()).unwrap()]);
            } else {
                ranges.extend([u32::MAX, 0]);
            }
        }
        let view = ffi::cli_vnext_view_id(&ids).unwrap();
        assert_eq!(
            view,
            i64::from(view_id(&runner, "probe")),
            "view {i} {ids:?}"
        );
        calls[0] += 1;
        let text = text_of(&runner, "probe");
        let size = ffi::cli_vnext_text(&data, &ranges, &mut dst[..text.len()]).unwrap();
        assert_eq!(
            usize::try_from(size).ok(),
            Some(text.len()),
            "text {i} {data:?} {ranges:?}"
        );
        assert_eq!(
            &dst[..text.len()],
            text.as_bytes(),
            "text {i} {data:?} {ranges:?}"
        );
        calls[1] += 1;
        let source = std::str::from_utf8(&data).unwrap();
        let Err(DataError::Unavailable(answer)) = EmptySource.query(source, &[]) else {
            panic!()
        };
        let size = ffi::cli_vnext_unavailable(&data, &mut dst[..answer.len()]).unwrap();
        assert_eq!(
            usize::try_from(size).ok(),
            Some(answer.len()),
            "query {i} {data:?}"
        );
        assert_eq!(
            &dst[..answer.len()],
            answer.as_bytes(),
            "query {i} {data:?}"
        );
        calls[2] += 1;
    }
    println!(
        "{{\"view_id\":{},\"text_of\":{},\"query\":{}}}",
        calls[0], calls[1], calls[2]
    );
}
