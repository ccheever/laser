type Names = Vec<(String, (&'static str, Option<Shape>))>;
#[derive(Default)]
struct Registry {
    keys: Vec<u8>,
    index: k::GwfIndex,
    rows: Names,
    slots: Vec<k::GwfSlot>,
}

fn path(owner: &str, id: u64, variant: bool) -> Result<String, String> {
    let mut bytes = buffer(owner.len(), 24)?;
    let n = k::gw_key(&mut bytes, owner.as_bytes(), id, variant).unwrap();
    Ok(written(bytes, n))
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
        // Loans can grow to the binding limit. K owns publication and
        // collision detection, including when both loans are already full.
        fn loan<T: Default + Clone>(v: &mut Vec<T>, need: usize) -> Result<(), String> {
            if need > v.len() {
                let size=need.max(v.len().saturating_mul(2)).min(u32::MAX as usize);
                v.try_reserve_exact(size-v.len()).map_err(|_| TOO_LARGE.to_owned())?;
                v.resize(size,T::default());
            }
            Ok(())
        }
        extent(key.len(),0)?;
        loan(&mut self.keys,(self.index.used as usize).saturating_add(key.len()))?;
        loan(&mut self.slots,(self.index.count as usize).saturating_add(1))?;
        self.index=k::gwf_insert(self.index,&mut self.slots,&mut self.keys,key.as_bytes()).unwrap();
        if self.index.refused!=0 { return Err(TOO_LARGE.to_owned()); }
        let at=self.index.found;
        if at==0 {
            self.rows.push((key,(name,shape.cloned())));
            return Ok(());
        }
        let (held, was) = &mut self.rows[at as usize - 1].1;
        match k::gw_collision(
            held.as_bytes(),
            name.as_bytes(),
            was.is_some(),
            shape.is_some(),
            was.as_ref() == shape,
        )
        .unwrap()
        {
            code @ (1 | 2) => {
                let mut dst = buffer(
                    extent(key.len(), held.len())? as usize,
                    extent(name.len(), 128)? as usize,
                )?;
                let n = k::gw_clash(
                    &mut dst,
                    code,
                    held.as_bytes(),
                    name.as_bytes(),
                    key.as_bytes(),
                )
                .unwrap();
                return Err(written(dst, n));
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
                1 => match k::gw_declare(tag, name.as_bytes(), map.is_some()).unwrap() {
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
        extent(name.len(), 0)?;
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
    let mut registry = Registry {
        ..Default::default()
    };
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
        .slots
        .into_iter()
        .take(registry.index.count as usize)
        .map(|i| rows[i.handle as usize - 1].take().unwrap())
        .collect())
}
