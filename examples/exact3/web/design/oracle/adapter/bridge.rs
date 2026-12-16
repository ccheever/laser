use design as k;
include!("messages.rs");

pub(crate) fn retained(flat: bool) -> String {
    let mut buf = vec![0; 256];
    let n = k::web_design_retained(flat as u8, &mut buf).unwrap();
    buf.truncate(n.try_into().unwrap());
    String::from_utf8(buf).unwrap()
}

fn table(
    styles: &impl serde::Serialize,
    sites: &impl serde::Serialize,
    hash: &str,
    dials: Option<serde_json::Value>,
    css: Option<&String>,
) -> serde_json::Value {
    let a = serde_json::to_vec(styles).unwrap();
    let b = serde_json::to_vec(sites).unwrap();
    let c = serde_json::to_vec(hash).unwrap();
    let d = dials
        .map(|d| serde_json::to_vec(&d).unwrap())
        .unwrap_or_default();
    let e = css
        .map(|s| serde_json::to_vec(s).unwrap())
        .unwrap_or_default();
    let mut dst = vec![0; a.len() + b.len() + c.len() + d.len() + e.len() + 128];
    let n = k::web_design_table(&a, &b, &c, &d, &e, &mut dst).unwrap();
    serde_json::from_slice(&dst[..usize::try_from(n).unwrap()]).unwrap()
}

fn with_dial_range(
    source: &str,
    name: &str,
    dial: Option<&exact_forma::Dial>,
    value: &str,
    range: &exact_session_host::DialRange,
) -> Result<String, String> {
    use exact_forma::DialKind;
    let kind = match dial.map(|d| d.kind) {
        None | Some(DialKind::Color) => 0,
        Some(DialKind::Length) => 1,
        Some(DialKind::Number) => 2,
    };
    let old = dial.map(|d| d.value.value.as_str()).unwrap_or("");
    let (line, col) = dial
        .map(|d| (d.value.line, d.value.col))
        .unwrap_or_default();
    let limits = dial.and_then(|d| d.range.as_ref());
    let (low, high) = limits
        .map(|(a, b)| (a.as_str(), b.as_str()))
        .unwrap_or_default();
    let prior = dial
        .and_then(|d| d.meta.iter().find(|(key, _)| key == "step"))
        .map(|(_, v)| v.as_str());
    let step = range.step.as_deref();
    let flags = step.is_some() as u8 + 2 * limits.is_some() as u8 + 4 * prior.is_some() as u8;
    let mut dst = vec![0; source.len() + range.bounds.len() + step.unwrap_or("").len() + 12];
    let mut run = |signal| k::web_design_range_mode(
        source.as_bytes(),
        old.as_bytes(),
        value.as_bytes(),
        range.bounds.as_bytes(),
        step.unwrap_or("").as_bytes(),
        low.as_bytes(),
        high.as_bytes(),
        prior.unwrap_or("").as_bytes(),
        kind,
        flags,
        line as u32,
        col as u32,
        signal,
        &mut dst,
    )
    .unwrap();
    let mut n = run(true);
    if n == -18 {
        // overflow-checks is independent of debug-assertions.
        let _ = std::hint::black_box(0usize) - 1;
        n = run(false);
    }
    if n < 0 {
        return Err(message(n, kind, name));
    }
    dst.truncate(n as usize);
    Ok(String::from_utf8(dst).unwrap())
}

#[derive(Clone, Default)]
pub(crate) struct StoredScripts {
    text: Vec<u8>,
    spans: Vec<u32>,
}
impl StoredScripts {
    fn push(&mut self, file: &str, parts: [&str; 5], keys: Option<bool>) {
        for s in std::iter::once(file).chain(parts) {
            self.text.extend_from_slice(s.as_bytes());
            self.spans.push(s.len().try_into().unwrap());
        }
        self.spans.push(keys.map_or(0, |x| 1 + x as u32));
    }
    fn replay(&self, other: &Self, compare: bool) -> [u64; 8] {
        let mut w = [0; 8];
        let text = [self.text.as_slice(), other.text.as_slice()].concat();
        let spans = [self.spans.as_slice(), other.spans.as_slice()].concat();
        assert_eq!(
            k::web_design_scripts(
                &text,
                &spans,
                (self.spans.len() / 7).try_into().unwrap(),
                compare as u8,
                1,
                &mut w
            )
            .unwrap(),
            0
        );
        w
    }
}

#[derive(Clone)]
pub(crate) enum EditScripts {
    Store(Arc<StoredScripts>),
    Compare {
        installed: Arc<StoredScripts>,
        seen: BTreeMap<String, bool>,
        bytes: u64,
    },
}
impl Default for EditScripts {
    fn default() -> Self {
        Self::Store(Arc::default())
    }
}
impl EditScripts {
    pub fn route(&mut self, file: &str, parts: [&str; 5], keys: Option<bool>) {
        match self {
            Self::Store(log) => Arc::make_mut(log).push(file, parts, keys),
            Self::Compare {
                installed,
                seen,
                bytes,
            } => {
                let mut row = StoredScripts::default();
                row.push(file, parts, keys);
                let w = installed.replay(&row, true);
                seen.insert(file.into(), w[7] != 0);
                *bytes += w[4];
            }
        }
    }
    fn against(&self) -> Self {
        let Self::Store(base) = self else {
            unreachable!()
        };
        Self::Compare {
            installed: base.clone(),
            seen: BTreeMap::new(),
            bytes: 0,
        }
    }
    fn matches(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Store(a), Self::Store(b)) => a.replay(b, false)[6] != 0,
            (
                Self::Store(a),
                Self::Compare {
                    installed, seen, ..
                },
            ) => {
                let v: Vec<_> = seen.values().map(|b| *b as u8).collect();
                k::web_design_agrees(Arc::ptr_eq(a, installed), self.work().0 as u32, &v).unwrap()
            }
            _ => false,
        }
    }
    fn work(&self) -> (usize, usize, usize) {
        match self {
            Self::Store(a) => {
                let w = a.replay(&StoredScripts::default(), false);
                (w[0] as usize, w[1] as usize, w[2] as usize)
            }
            Self::Compare { seen, bytes, .. } => (seen.len(), *bytes as usize, 0),
        }
    }
}

fn transition(
    op: u8,
    revision: &Arc<()>,
    base: &Arc<()>,
    reopen: bool,
    shape: bool,
) -> Result<[u32; 7], String> {
    let mut slots = [0; 7];
    let id = if Arc::ptr_eq(revision, base) { 1 } else { 2 };
    match k::web_design_transition(op, reopen as u8, shape as u8, 1, id, 3, &mut slots).unwrap() {
        0 => Ok(slots),
        5 => Err("The prepared edit belongs to an older page revision; prepare it again".into()),
        6 => Err("This checked token edit requires opening its replacement".into()),
        7 => Err("The replacement needs the current checked token edit; prepare it again".into()),
        s => panic!("unexpected transition {s}"),
    }
}

impl Shape {
    fn changes(&self, other: &Self, same: bool) -> u32 {
        (self.environment != other.environment) as u32
            | (((self.mode_css != other.mode_css) as u32) << 1)
            | (((self.has_omitted_styles != other.has_omitted_styles) as u32) << 2)
            | ((other.shadow.used as u32) << 3)
            | (((self.paired_documents != other.paired_documents) as u32) << 4)
            | (((self.shadow.alternatives != other.shadow.alternatives) as u32) << 5)
            | (((!same) as u32) << 6)
    }
    fn sheet(&self, other: &Self) -> u32 {
        k::web_design_sheet_change(
            self.sheets.len() as u32,
            self.sheets.keys().eq(other.sheets.keys()),
            self.sheets == other.sheets,
        )
        .unwrap()
    }
    fn css(&self, action: i32) -> Option<String> {
        (action == 1).then(|| crate::output::document_sheet(self.sheets.values().next().unwrap()))
    }
}

fn design_refused(code: i32, name: &str) -> String {
    match code {
        -1=>"The edit changes stylesheets across documents; reopen the page on the edited source".into(),
        -2=>"This box-shadow changes the document color scheme. Author the paired shadow in Contract and reopen.".into(),
        -3=>"The edited page differs beyond its styles, so it cannot be kept in place; reopen the page on the edited source".into(),
        -4=>format!("{name}: publication inputs changed; reopen the page before editing tokens"),
        -5=>format!("{name}: editing this token changes a live mode rule; rebuild the page"),
        -6=>format!("{name}: editing this token changes omitted style readers. Change the design and reopen the page."),
        -7=>format!("{name}: editing this token changes the document scheme for a paired box-shadow; rebuild the page"),
        -8=>format!("{name}: editing this token changes a live box-shadow; rebuild the page"),
        -9=>format!("`{name}` changes the running page beyond its style table. Author the dial in the selected design and reopen the page."),
        -10=>"The paired colour changes the scheme across documents; author it in Forma and reopen the page".into(),
        _=>panic!("unexpected action {code}")
    }
}
