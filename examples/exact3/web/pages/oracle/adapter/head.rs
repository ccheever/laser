use crate::census::Census;
use crate::pages_bridge::{k, pack, text};
use crate::plan::Plan;
use exact_kernel_style::PropId;
use std::collections::BTreeSet;

pub(crate) fn field(id: PropId) -> Option<&'static str> {
    match k::web_pages_field(
        id as u32,
        PropId::HeadTitle as u32,
        PropId::HeadDescription as u32,
        PropId::HeadStatus as u32,
    )
    .unwrap()
    {
        1 => Some("title"),
        2 => Some("description"),
        3 => Some("status"),
        0 => None,
        _ => unreachable!(),
    }
}
pub(crate) fn enabled(plan: &Plan) -> bool {
    let kinds: Vec<_> = plan.nodes.iter().map(|n| n.node_type).collect();
    k::web_pages_enabled(&kinds, exact_kernel_style::NodeType::Head as u8).unwrap()
}
pub(crate) fn helper(plan: &Plan, census: &Census) -> String {
    let on = enabled(plan);
    let title = crate::resource::quote(&census.title);
    let split = crate::routes::split::selected(plan);
    let result =
        text(|dst| k::web_head_emit(on, census.fragment.is_some(), split, title.as_bytes(), dst));
    if std::env::var_os("PAGES_HELPERS").is_some() {
        use crate::pages_bridge::{hex, record};
        record(format!(
            "helper {on} {} {split} {} {}",
            census.fragment.is_some(),
            hex(&title),
            hex(&result)
        ));
    }
    result
}
pub(crate) fn patch_end(plan: &Plan, census: &Census) -> &'static str {
    if k::web_pages_patch_end(enabled(plan), census.fragment.is_some()).unwrap() {
        "if(parent===r)documentHead();"
    } else {
        ""
    }
}
pub(crate) fn simple_patch(plan: &Plan, template: &str, census: &Census) -> Result<String, String> {
    let mut dst = vec![0; template.len() + 32];
    let n = k::web_pages_patch(
        enabled(plan),
        census.fragment.is_some(),
        template.as_bytes(),
        &mut dst,
    )
    .unwrap();
    if n == -3 {
        return Err("event attachment needs exactly one \"/*head.patch-end*/\" hook; restore the DOM attachment seam".to_owned());
    }
    dst.truncate(usize::try_from(n).unwrap());
    Ok(String::from_utf8(dst).unwrap())
}

pub(crate) fn parse_closure_limit(value: Option<&serde_json::Value>) -> Result<usize, String> {
    let n = value.and_then(|v| v.as_u64());
    match k::web_pages_limit(value.is_some(), n.is_some(), n.unwrap_or(0)).unwrap() {
        -1 => Err("web_closure_limit needs a positive integer".into()),
        -2 => Err(format!(
            "web_closure_limit must be between 1 and {MAX_LIMIT}"
        )),
        x => Ok(usize::try_from(x).unwrap()),
    }
}

pub(crate) struct KnownUrls {
    wide: Option<Vec<String>>,
    bytes: Vec<u8>,
    ends: Vec<u32>,
    state: [u64; 2],
    index: Vec<u32>,
}

impl KnownUrls {
    #[cfg(test)]
    pub(crate) fn new(plan: &Plan, docs: &[(String, String)], shells: &BTreeSet<String>) -> Self {
        Self::with_limit(plan, docs, shells, DEFAULT_LIMIT)
    }

    pub(crate) fn with_limit(
        plan: &Plan,
        docs: &[(String, String)],
        shells: &BTreeSet<String>,
        limit: usize,
    ) -> Self {
        let static_urls = crate::static_pages::enumerated_urls(plan).unwrap_or_default();
        let packed = pack(docs.iter().map(|p| p.0.as_str()));
        let wide = packed
            .is_none()
            .then(|| docs.iter().map(|p| p.0.clone()).collect());
        let (bytes, ends) = packed.unwrap_or_default();
        let flags: Vec<_> = docs
            .iter()
            .map(|(url, file)| {
                u8::from(file == "404.html")
                    | (u8::from(shells.contains(file)) << 1)
                    | (u8::from(static_urls.binary_search(url).is_ok()) << 2)
            })
            .collect();
        let count = k::web_pages_known(&flags).unwrap();
        Self {
            wide,
            bytes,
            ends,
            index: Vec::new(),
            state: [count.into(), limit as u64],
        }
    }

    fn overflow(&self) -> String {
        text(|dst| k::web_pages_overflow(self.state[1], dst))
    }
    fn insert(&mut self, url: &str) -> Result<bool, String> {
        let len = self.bytes.len();
        let count = self.ends.len();
        if self.wide.is_none()
            && (url.len() > crate::pages_bridge::MAX - len || count >= crate::pages_bridge::MAX / 4)
        {
            let rows = self
                .ends
                .windows(2)
                .map(|w| {
                    std::str::from_utf8(&self.bytes[w[0] as usize..w[1] as usize])
                        .unwrap()
                        .to_owned()
                })
                .collect();
            self.wide = Some(rows);
            self.bytes = vec![];
            self.ends = vec![];
            self.index = vec![];
        }
        if let Some(rows) = &mut self.wide {
            return match crate::pages_bridge::wide_entry(rows, url, self.state, 65536) {
                0 => Ok(false),
                1 => {
                    rows.push(url.into());
                    self.state[0] += 1;
                    Ok(true)
                }
                -1 => Err(self.overflow()),
                _ => unreachable!(),
            };
        }
        self.bytes.resize(len + url.len(), 0);
        if self.index.len() <= count * 2 {
            self.index = vec![0; count.next_power_of_two() * 2 + 1];
        }
        self.ends.push(0);
        let r = k::web_pages_admit(
            url.as_bytes(),
            &mut self.bytes,
            &mut self.ends,
            &mut self.state,
            &mut self.index,
        )
        .unwrap();
        if r == 1 {
            return Ok(true);
        }
        self.bytes.truncate(len);
        self.ends.truncate(count);
        match r {
            0 => Ok(false),
            -1 => Err(self.overflow()),
            _ => panic!("invalid cold URL storage {r}"),
        }
    }
}
