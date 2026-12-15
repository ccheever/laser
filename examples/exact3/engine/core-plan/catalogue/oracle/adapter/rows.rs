use crate::{k, support::Lower};
use exact_plan::Plan;

impl crate::Links {
    pub(super) fn supports<const DATA: bool, const SELECT: u32>(
        &self,
        key: &str,
        lookup: &impl Fn(&str) -> Option<Lower>,
        routed: bool,
        controls: bool,
    ) -> bool {
        let reply = match k::cp_catalogue_request(key.as_bytes()).unwrap() {
            1 => lookup(key).is_some(),
            2 => (self.opcodes)(&key[7..]),
            _ => panic!(),
        };
        let links = u32::from(DATA)
            | self.data.map_or(0, |d| {
                (u32::from(d.viewport.is_some()) << 1)
                    | (u32::from(d.terminal_surface.is_some()) << 2)
                    | (u32::from(d.host_facts.is_some()) << 3)
                    | (u32::from(d.accounts) << 4)
            });
        k::cp_supports(key.as_bytes(), SELECT, links, routed, controls, reply).unwrap()
    }
}
pub(crate) struct Sources<'a> {
    text: Vec<u8>,
    rows: Vec<u32>,
    kinds: Vec<u8>,
    _plan: std::marker::PhantomData<&'a Plan>,
}
impl<'a> Sources<'a> {
    pub(crate) fn new(p: &'a Plan) -> Self {
        let mut rows = Vec::new();
        let mut text = Vec::new();
        let mut add = |id: exact_plan::generated::SourcesId, package: &str, tag: u32| {
            for s in [p.str(p.sources[id.0 as usize].name), package] {
                rows.extend([
                    u32::try_from(text.len()).unwrap(),
                    u32::try_from(s.len()).unwrap(),
                ]);
                text.extend_from_slice(s.as_bytes());
            }
            rows.push(tag);
        };
        for f in &p.fetches {
            add(f.source, "", 0)
        }
        for m in &p.modules {
            add(m.source, p.str(m.package), 1 + u32::from(m.live))
        }
        let mut kinds = vec![0; rows.len() / 5];
        assert_eq!(k::cp_sources_new(&text, &rows, &mut kinds).unwrap(), 0);
        Self {
            text,
            rows,
            kinds,
            _plan: Default::default(),
        }
    }
    pub(crate) fn kind<'b>(&self, source: &'b str) -> &'b str {
        match k::cp_sources_kind(&self.text, &self.rows, &self.kinds, source.as_bytes()).unwrap() {
            0 => source,
            i => crate::catalog::SPECIAL[i as usize],
        }
    }
}
