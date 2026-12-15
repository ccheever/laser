use laser_style as k;
impl ClipPath {
    pub(crate) fn grammar(css: &str) -> Option<Self> {
        let mut shape = [0; 130];
        let mut rows = vec![0; 112];
        let mut commands = vec![0; 144];
        loop {
            let v = k::ks_clip_path_grammar(css.as_bytes(), &mut shape, &mut rows, &mut commands)
                .unwrap();
            let n = v.commands as usize;
            return Some(Self(match v.tag {
                0 => Clip::None,
                1 => Clip::Url(css[v.url as usize..][..n].into()),
                2 => Clip::Path(
                    FillRule::ALL[v.rule as usize],
                    rows[..7 * n]
                        .chunks_exact(7)
                        .map(|r| {
                            let args = match r[0] {
                                1 | 2 => &r[5..],
                                3 => &r[1..],
                                4 => &r[7..],
                                _ => unreachable!(),
                            };
                            (
                                b" MLCZ"[r[0] as usize] as char,
                                args.iter().copied().map(f32::from_bits).collect(),
                            )
                        })
                        .collect(),
                ),
                3 => Clip::Shape(Box::new(CssShape::unpack(&shape[..v.shape as usize]))),
                4 => return None,
                5 => {
                    rows.resize(rows.len() * 2, 0);
                    commands.resize(commands.len() * 2, 0);
                    continue;
                }
                _ => unreachable!(),
            }));
        }
    }
    pub fn css(&self) -> String {
        let mut shape = Vec::new();
        let mut rows = Vec::new();
        let mut id = "";
        let mut rule = 0;
        let tag = match &self.0 {
            Clip::None => 0,
            Clip::Url(s) => {
                id = s;
                1
            }
            Clip::Path(r, cmds) => {
                rule = *r as u32;
                for (c, args) in cmds {
                    let mut item = [0u32; 7];
                    item[0] = match *c {
                        'M' => 1,
                        'L' => 2,
                        'C' => 3,
                        'Z' => 4,
                        _ => unreachable!(),
                    };
                    for (word, f) in item[7 - args.len()..].iter_mut().zip(args) {
                        *word = f.to_bits()
                    }
                    rows.extend(item);
                }
                2
            }
            Clip::Shape(v) => {
                shape = v.words();
                3
            }
        };
        crate::shape::text(|dst| {
            k::ks_clip_path_css(tag, rule, id.as_bytes(), &shape, &rows, dst).unwrap()
        })
    }
}
