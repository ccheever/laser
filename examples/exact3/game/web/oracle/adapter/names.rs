type Names = Vec<(String, (&'static str, Option<Shape>))>;
#[derive(Default)]
struct Registry {
    rows: Names,
    sorted: Vec<u32>,
}

fn path(owner: &str, id: u64, variant: bool) -> Result<String, String> {
    let mut dst = [0; 32];
    let prefix: &[u8] = if owner.is_empty() { b"" } else { b"@" };
    let n = k::gw_key(&mut dst, prefix, id, variant).unwrap();
    Ok(expanded(&dst[..n as usize], &[(owner, 0)]))
}
fn key(id: u64) -> String {
    path("", id, false).unwrap()
}

impl Registry {
    fn put(
        &mut self,
        key: String,
        name: &'static str,
        shape: Option<&Shape>,
    ) -> Result<(), String> {
        extent(self.rows.len(), 3)?;
        let Some(at) = exact_game_web::wide::insert(&mut self.sorted, &key, |i| &self.rows[i].0)
        else {
            self.rows.push((key, (name, shape.cloned())));
            return Ok(());
        };
        let (held, was) = &mut self.rows[at].1;
        match k::gw_collision(
            b"",
            if exact_game_web::wide::compare(held, name) == 0 {
                b""
            } else {
                b"x"
            },
            was.is_some(),
            shape.is_some(),
            was.as_ref() == shape,
        )
        .unwrap()
        {
            code @ (1 | 2) => {
                let mut dst = [0; 192];
                let n = k::gw_clash(&mut dst, code, b"@", b"%", b"~").unwrap();
                return Err(expanded(
                    &dst[..n as usize],
                    &[(held, 0), (name, 0), (&key, 0)],
                ));
            }
            3 => *was = shape.cloned(),
            _ => {}
        }
        Ok(())
    }
    fn walk(
        &mut self,
        node: Loan,
        owner: &str,
        map: Option<&str>,
        parent: u64,
    ) -> Result<(), String> {
        let (tag, _, id, name, count) = node.info()?;
        let mut scoped = None;
        for cursor in 0.. {
            let req = k::gw_visit(tag, count, cursor).unwrap();
            match req as u32 {
                0 => break,
                1 => match k::gw_declare(tag, prefix(name), map.is_some()).unwrap() {
                    0 => {}
                    1 => self.put(key(id), name, node.shape())?,
                    role @ (2 | 3) => {
                        let at = path(map.unwrap_or(owner), id, false)?;
                        self.put(at.clone(), name, node.shape())?;
                        self.put(key(id), name, Some(&Shape::Bool))?;
                        if role == 3 {
                            scoped = Some(at);
                        }
                    }
                    4 => self.put(path(&key(parent), id, true)?, name, None)?,
                    _ => unreachable!(),
                },
                2 => self.walk(
                    node.child((req >> 32) as usize),
                    owner,
                    scoped.as_deref().or(map),
                    id,
                )?,
                _ => {}
            }
        }
        Ok(())
    }
}

// These are borrowed dependency objects. K addresses a child by ordinal.
#[derive(Clone, Copy)]
enum Loan<'a> {
    S(&'a Shape),
    F(&'a exact_game_core::data::Field),
    V(&'a exact_game_core::data::Variant),
}
impl<'a> Loan<'a> {
    fn info(self) -> Result<(u32, u32, u64, &'static str, u32), String> {
        use Shape::*;
        let (tag, arg) = match self {
            Self::S(s) => match s {
                Bool => (0, 0),
                U8 => (1, 0),
                U16 => (2, 0),
                U32 => (3, 0),
                U64 => (4, 0),
                I8 => (5, 0),
                I16 => (6, 0),
                I32 => (7, 0),
                I64 => (8, 0),
                F32 => (9, 0),
                F64 => (10, 0),
                Str(n) => (11, n.0),
                Seq(_, n) => (12, n.0),
                Array(_, n) => (13, *n),
                Option(_) => (14, 0),
                Record(_) => (15, 0),
                Enum(_) => (16, 0),
            },
            Self::F(f) => (17, f.tag),
            Self::V(v) => (18, v.tag),
        };

        let (id, name, len) = match self {
            Self::S(Record(r)) => (r.id, r.name, r.fields.len()),
            Self::S(Enum(e)) => (e.id, e.name, e.variants.len()),
            Self::F(f) => (f.tag.into(), f.name, 0),
            Self::V(v) => (v.tag.into(), v.name, v.fields.len()),
            _ => (0, "", 0),
        };
        extent(len, 2)?;
        Ok((tag, arg, id, name, extent(len, 0)?))
    }
    fn shape(self) -> Option<&'a Shape> {
        match self {
            Self::S(s) => Some(s),
            _ => None,
        }
    }
    fn child(self, i: usize) -> Self {
        use Shape::*;
        match self {
            Self::S(Seq(s, _) | Array(s, _) | Option(s)) => Self::S(s),
            Self::S(Record(r)) => Self::F(&r.fields[i]),
            Self::S(Enum(e)) => Self::V(&e.variants[i]),
            Self::F(f) => Self::S(&f.shape),
            Self::V(v) => Self::F(&v.fields[i]),
            _ => unreachable!(),
        }
    }
}
fn sidecar(registration: &Registration, more: &[Shape]) -> Result<Names, String> {
    let mut registry = Registry::default();
    for list in registration.lists().iter().copied().map(Some).chain([None]) {
        let (cols, looks, res) = list.map_or((0, 0, 0), |l| {
            (l.columns.len(), l.looks.len(), l.resources.len())
        });
        let columns = extent(cols, 0)?;
        let views = extent(looks, 0)?;
        let resources = extent(res, 0)?;
        extent(extent(cols, looks)? as usize, extent(res, 1)? as usize)?;
        let roots = extent(more.len(), 0)?;
        for cursor in 0.. {
            let req =
                k::gw_registry(list.is_none(), cursor, columns, views, resources, roots).unwrap();
            let i = (req >> 32) as usize;
            match req as u32 {
                0 => break,
                1 => {
                    let l = list.unwrap();
                    registry.put(key(l.id.0), l.name, None)?;
                }
                2 => {
                    let c = &list.unwrap().columns[i];
                    registry.put(key(c.id), c.name, None)?;
                    if let Some(s) = (c.kind)(k::gw_column_width().unwrap() as usize).shape() {
                        registry.walk(Loan::S(&s), &key(c.id), None, 0)?;
                    }
                }
                3 => {
                    let l = &list.unwrap().looks[i];
                    registry.put(key(l.id), l.name, None)?;
                }
                4 => {
                    let r = &list.unwrap().resources[i];
                    registry.put(key(r.id), r.name, None)?;
                    registry.walk(Loan::S(&(r.shape)()), &key(r.id), None, 0)?;
                }
                5 => {
                    let mut buf = vec![0; 9];
                    let n = k::gw_root(&mut buf, u32::try_from(i).unwrap()).unwrap();
                    registry.walk(Loan::S(&more[i]), &written(buf, n), None, 0)?;
                }
                _ => unreachable!(),
            }
        }
    }
    let mut rows: Vec<_> = registry.rows.into_iter().map(Some).collect();
    Ok(registry
        .sorted
        .into_iter()
        .map(|i| rows[i as usize - 1].take().unwrap())
        .collect())
}
