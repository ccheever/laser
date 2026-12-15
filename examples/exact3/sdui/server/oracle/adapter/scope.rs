#[derive(Clone, Debug, Default)]
struct Forest {
    pool: Vec<u8>,
    words: Vec<u64>,
    cursor: [u32; 3],
}
impl Forest {
    fn append(&mut self, op: u32, fb: bool, header: &[u64], text: &[u8], kids: Forest) {
        self.pool
            .resize(self.pool.len() + text.len() + kids.pool.len(), 0);
        self.words
            .resize(self.words.len() + kids.words.len() + 12, 0);
        let result = ss_bindings::routes::ffi::ss_scope_append(
            op,
            fb,
            header,
            text,
            &kids.pool,
            &kids.words,
            kids.cursor[2],
            &mut self.pool,
            &mut self.words,
            &mut self.cursor,
        )
        .unwrap();
        assert_eq!(result, 0);
        self.pool.truncate(self.cursor[0] as usize);
        self.words.truncate(self.cursor[1] as usize);
    }
    fn push(&mut self, node: ScreenNode) {
        let (pool, words) = pack_tree(&[node]);
        let cursor = [pool.len() as u32, words.len() as u32, 1];
        self.append(
            10,
            false,
            &[],
            &[],
            Self {
                pool,
                words,
                cursor,
            },
        );
    }
}

pub struct NodeScope<'a> {
    children: &'a mut Forest,
}
impl NodeScope<'_> {
    fn make(
        &mut self,
        op: u32,
        style: StyleSpec,
        slot: Option<String>,
        first: &str,
        second: &str,
        fb: bool,
        kids: Forest,
    ) {
        let mut data = vec![];
        let mut head = [u64::MAX; 9];
        if let Some(name) = slot {
            head[0] = span(&mut data, &name);
        }
        head[1] = span(&mut data, first);
        head[2] = span(&mut data, second);
        for (i, s) in [
            &style.surface,
            &style.tone,
            &style.emphasis,
            &style.padding,
            &style.gap,
            &style.align,
        ]
        .into_iter()
        .enumerate()
        {
            if let Some(s) = s {
                head[i + 3] = span(&mut data, s);
            }
        }
        self.children.append(op, fb, &head, &data, kids);
    }
    pub fn push(&mut self, node: ScreenNode) {
        self.children.push(node);
    }
    fn group(
        &mut self,
        op: u32,
        style: impl Into<StyleSpec>,
        build: impl FnOnce(&mut NodeScope<'_>),
    ) {
        let mut kids = Forest::default();
        build(&mut NodeScope {
            children: &mut kids,
        });
        self.make(op, style.into(), None, "", "", false, kids);
    }
    pub fn column(&mut self, style: impl Into<StyleSpec>, build: impl FnOnce(&mut NodeScope<'_>)) {
        self.group(0, style, build)
    }
    pub fn row(&mut self, style: impl Into<StyleSpec>, build: impl FnOnce(&mut NodeScope<'_>)) {
        self.group(1, style, build)
    }
    pub fn card(&mut self, style: impl Into<StyleSpec>, build: impl FnOnce(&mut NodeScope<'_>)) {
        self.group(2, style, build)
    }
    pub fn text(&mut self, style: impl Into<StyleSpec>, text: impl Into<String>) {
        self.make(
            3,
            style.into(),
            None,
            &text.into(),
            "",
            false,
            Forest::default(),
        );
    }
    pub fn slot_text(
        &mut self,
        slot: impl Into<String>,
        style: impl Into<StyleSpec>,
        text: impl Into<String>,
    ) {
        let slot = slot.into();
        self.make(
            4,
            style.into(),
            Some(slot),
            &text.into(),
            "",
            false,
            Forest::default(),
        );
    }
    pub fn slot_kpi(
        &mut self,
        slot: impl Into<String>,
        style: impl Into<StyleSpec>,
        label: impl Into<String>,
        value: impl Into<String>,
    ) {
        let slot = slot.into();
        self.make(
            5,
            style.into(),
            Some(slot),
            &label.into(),
            &value.into(),
            false,
            Forest::default(),
        );
    }
    pub fn button(
        &mut self,
        style: impl Into<StyleSpec>,
        label: impl Into<String>,
        action: impl Into<String>,
    ) {
        self.make(
            6,
            style.into(),
            None,
            &label.into(),
            &action.into(),
            false,
            Forest::default(),
        );
    }
    pub fn slot_button(
        &mut self,
        slot: impl Into<String>,
        style: impl Into<StyleSpec>,
        label: impl Into<String>,
        action: impl Into<String>,
    ) {
        let slot = slot.into();
        self.make(
            7,
            style.into(),
            Some(slot),
            &label.into(),
            &action.into(),
            false,
            Forest::default(),
        );
    }
    pub fn island(
        &mut self,
        component: impl Into<String>,
        slot: impl Into<String>,
        fallback: Option<ScreenNode>,
        build: impl FnOnce(&mut NodeScope<'_>),
    ) {
        let mut kids = Forest::default();
        let fb = fallback.is_some();
        if let Some(node) = fallback {
            kids.push(node);
        }
        build(&mut NodeScope {
            children: &mut kids,
        });
        let component = component.into();
        self.make(
            8,
            StyleSpec::default(),
            Some(slot.into()),
            &component,
            "",
            fb,
            kids,
        );
    }
    pub fn deferred_slot(
        &mut self,
        slot: impl Into<String>,
        style: impl Into<StyleSpec>,
        fallback: impl Into<String>,
    ) {
        let slot = slot.into();
        self.make(
            9,
            style.into(),
            Some(slot),
            &fallback.into(),
            "",
            false,
            Forest::default(),
        );
    }
}
