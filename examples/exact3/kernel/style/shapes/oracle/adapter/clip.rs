use laser_style as k;

pub(crate) fn register() {
    let mut state = crate::corner::SESSION.lock().unwrap();
    *state = k::ks_clip_register(&state).unwrap();
    assert_ne!(state.flags, 0);
}

type Commands = Vec<(char, Vec<f32>)>;
#[derive(Clone)]
pub struct ClipPath {
    header: k::KsClipPath,
    id: Box<[u8]>,
    geometry: Box<[u64]>,
    rows: Box<[u32]>,
    projection: std::sync::OnceLock<Commands>,
}

impl Default for ClipPath {
    fn default() -> Self {
        Self::grammar("none").unwrap()
    }
}
impl PartialEq for ClipPath {
    fn eq(&self, b: &Self) -> bool {
        k::ks_clip_equal(
            &self.header,
            &b.header,
            &self.id,
            &b.id,
            &self.geometry,
            &b.geometry,
            &self.rows,
            &b.rows,
        )
        .unwrap()
    }
}

impl ClipPath {
    pub fn parse(css: &str) -> Option<Self> {
        Self::dispatch(css, cfg!(target_arch = "wasm32"))
    }
    pub(crate) fn grammar(css: &str) -> Option<Self> {
        Self::dispatch(css, false)
    }
    fn dispatch(css: &str, web: bool) -> Option<Self> {
        u32::try_from(css.len()).ok()?;
        let state = *crate::corner::SESSION.lock().unwrap();
        let mut shape = [0; 130];
        let mut rows = Vec::new();
        let mut commands = Vec::new();
        let mut id = Vec::new();
        loop {
            let v = k::ks_clip_dispatch(
                &state,
                web,
                css.as_bytes(),
                &mut shape,
                &mut rows,
                &mut commands,
                &mut id,
            )
            .unwrap();
            match v.tag {
                4 => return None,
                5 => {
                    let n = k::ks_clip_capacity(rows.len().try_into().unwrap()).unwrap() as usize;
                    if n == 0 {
                        return None;
                    }
                    rows.resize(n, 0);
                    commands.resize(n, 0);
                }
                6 => id.resize(v.commands as usize, 0),
                _ => {
                    rows.truncate(k::ks_clip_word_span(&v, &rows).unwrap().count as usize);
                    return Some(Self {
                        header: v,
                        id: id.into_boxed_slice(),
                        geometry: shape[..v.shape as usize].into(),
                        rows: rows.into_boxed_slice(),
                        projection: Default::default(),
                    });
                }
            }
        }
    }
    pub fn css(&self) -> String {
        crate::shape::text(|dst| {
            k::ks_clip_path_css(
                self.header.tag,
                self.header.rule,
                &self.id,
                &self.geometry,
                &self.rows,
                dst,
            )
            .unwrap()
        })
    }
    pub fn rule(&self) -> FillRule {
        FillRule::ALL[k::ks_clip_path_rule(&self.header).unwrap() as usize]
    }
    pub fn url(&self) -> Option<&str> {
        let span = k::ks_clip_path_url(&self.header, &self.id).unwrap();
        (span.first != u32::MAX).then(|| {
            std::str::from_utf8(&self.id[span.first as usize..][..span.count as usize]).unwrap()
        })
    }
    pub fn commands(&self) -> &[(char, Vec<f32>)] {
        let n = k::ks_clip_path_commands(&self.header, &self.rows).unwrap();
        self.projection.get_or_init(|| {
            (0..n)
                .map(|i| {
                    let spec = k::ks_clip_command_at(&self.header, &self.rows, i).unwrap();
                    let args = &self.rows[spec.first as usize..][..spec.count as usize];
                    (
                        char::from_u32(spec.letter).unwrap(),
                        args.iter().copied().map(f32::from_bits).collect(),
                    )
                })
                .collect()
        })
    }
}

impl std::fmt::Debug for ClipPath {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        #[derive(Debug)]
        #[allow(dead_code)]
        struct CssShape {
            geometry: crate::shape::BasicShape,
            position_written: bool,
        }
        #[derive(Debug)]
        #[allow(dead_code)]
        enum Clip<'a> {
            None,
            Url(&'a str),
            Path(FillRule, &'a [(char, Vec<f32>)]),
            Shape(CssShape),
        }
        let item = match self.header.tag {
            0 => Clip::None,
            1 => Clip::Url(self.url().unwrap()),
            2 => Clip::Path(self.rule(), self.commands()),
            3 => Clip::Shape(CssShape {
                geometry: crate::shape::project(&self.geometry),
                position_written: self.geometry[0] != 4 && self.geometry[1] != 0,
            }),
            _ => unreachable!(),
        };
        f.debug_tuple("ClipPath").field(&item).finish()
    }
}
