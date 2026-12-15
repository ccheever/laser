type Names = Vec<(String, (&'static str, Option<Shape>))>;
#[derive(Default)]
struct Registry {
    keys: Vec<u8>,
    ends: Vec<u32>,
    rows: Names,
    sorted: Vec<u32>,
}

fn path(owner: &str, id: u64, variant: bool) -> String {
    let mut bytes = vec![0; owner.len() + 24];
    let n = k::gw_key(&mut bytes, owner.as_bytes(), id, variant).unwrap();
    written(bytes, n)
}
fn key(id: u64) -> String {
    path("", id, false)
}

impl Registry {
    fn put(
        &mut self,
        key: String,
        name: &'static str,
        shape: Option<&Shape>,
    ) -> Result<(), String> {
        let row = self.rows.len() as u32 + 1;
        let count = self.sorted.len() as u32;
        self.keys.extend(key.as_bytes());
        self.ends.push(self.keys.len().try_into().unwrap());
        self.sorted.push(0);
        let at = k::gw_index(&self.keys, &self.ends, &mut self.sorted, count, row).unwrap();
        if at == u32::MAX {
            self.rows.push((key, (name, shape.cloned())));
            return Ok(());
        }
        self.sorted.pop();
        self.ends.pop();
        self.keys.truncate(*self.ends.last().unwrap() as usize);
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
                let mut dst = vec![0; 128 + key.len() + held.len() + name.len()];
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
    fn walk(&mut self, s: &Shape, owner: &str, in_map: Option<&str>) -> Result<(), String> {
        match s {
            Shape::Record(r) => {
                let scope = k::gw_scope(r.name.as_bytes(), in_map.is_some()).unwrap();
                let at = path(
                    if scope == 0 {
                        ""
                    } else {
                        in_map.unwrap_or(owner)
                    },
                    r.id,
                    false,
                );
                self.put(at.clone(), r.name, Some(s))?;
                if scope != 0 {
                    self.put(key(r.id), r.name, Some(&Shape::Bool))?;
                }
                let map = if scope == 1 {
                    Some(at.as_str())
                } else {
                    in_map
                };
                for f in &r.fields {
                    self.walk(&f.shape, owner, map)?;
                }
            }
            Shape::Enum(e) => {
                self.put(key(e.id), e.name, Some(s))?;
                for v in &e.variants {
                    self.put(path(&key(e.id), v.tag.into(), true), v.name, None)?;
                    for f in &v.fields {
                        self.walk(&f.shape, owner, in_map)?;
                    }
                }
            }
            Shape::Seq(item, _) | Shape::Array(item, _) | Shape::Option(item) => {
                self.walk(item, owner, in_map)?
            }
            _ => {}
        }
        Ok(())
    }
}
fn sidecar(registration: &Registration, more: &[Shape]) -> Result<Names, String> {
    let mut registry = Registry {
        ends: vec![0],
        ..Default::default()
    };
    for list in registration.lists() {
        registry.put(key(list.id.0), list.name, None)?;
        for c in list.columns {
            registry.put(key(c.id), c.name, None)?;
            if let Some(s) = (c.kind)(64).shape() {
                registry.walk(&s, &key(c.id), None)?;
            }
        }
        for l in list.looks {
            registry.put(key(l.id), l.name, None)?;
        }
        for r in list.resources {
            registry.put(key(r.id), r.name, None)?;
            registry.walk(&(r.shape)(), &key(r.id), None)?;
        }
    }
    for (i, s) in more.iter().enumerate() {
        registry.walk(s, if i == 0 { "arguments" } else { "input" }, None)?;
    }
    let mut rows: Vec<_> = registry.rows.into_iter().map(Some).collect();
    Ok(registry
        .sorted
        .into_iter()
        .map(|i| rows[i as usize - 1].take().unwrap())
        .collect())
}
