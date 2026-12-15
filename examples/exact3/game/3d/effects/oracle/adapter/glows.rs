use g3_native as k;

// The loans vector holds opaque Rust solids. K chooses every placement,
// release and reissue. The other two vectors are K's retained storage.
pub(crate) struct Glows {
    bank: Vec<u32>,
    pool: Vec<u8>,
    loans: Vec<Option<Solid>>,
}

pub(crate) fn glows() -> Box<dyn Glowing> {
    let space = k::g3_glow_space(0, 0, 0).unwrap();
    Box::new(Glows {
        bank: vec![0; space.first as usize],
        pool: vec![],
        loans: vec![],
    })
}
impl Glows {
    fn update(
        &mut self,
        owner: &Owner,
        field: u32,
        track: Option<&Track<[f32; 3]>>,
        solid: Option<&Solid>,
    ) -> Option<Solid> {
        let key = key(owner);
        let pos = k::g3_glow_find(&self.bank, &self.pool, &key).unwrap();
        let space =
            k::g3_glow_space(self.bank[0], self.bank[1], key.len().try_into().unwrap()).unwrap();
        assert_ne!(space.first, 0);
        self.bank.resize(space.first as usize, 0);
        self.pool.resize(space.count as usize, 0);
        let t = track.map(raw);
        let req = k::g3_glow_set(
            pos,
            field,
            track.is_some() || solid.is_some(),
            &key,
            t.as_ref().map_or(&[][..], |v| &v[..]),
            &mut self.bank,
            &mut self.pool,
        )
        .unwrap();
        let row = req.first as usize;
        match req.op {
            1 => (),
            2 => self.loans.insert(row, None),
            3 => {
                self.loans.remove(row);
                return None;
            }
            _ => panic!("glow update refused"),
        }
        if req.target == 2 {
            self.loans[row] = solid.cloned();
        }
        (req.count != 0).then(|| self.loans[row].as_ref().unwrap().clone())
    }
}
impl Glowing for Glows {
    fn register(&self, r: &mut Registrar<'_>) {
        for i in 0..2 {
            match k::g3_glow_register(i).unwrap() {
                1 => r.look::<Glow>(),
                2 => r.displayed_tick(),
                _ => unreachable!(),
            }
        }
        r.shader_part(
            k::g3_glow_register(2).unwrap(),
            &[k::g3_glow_register(3).unwrap()],
        );
    }
    #[cfg(not(exact_baked_shaders))]
    fn text(&self, text: &mut String) {
        let cap = k::g3_glow_capacity(text.len().try_into().unwrap()).unwrap();
        let mut out = vec![0; cap as usize];
        let n = k::g3_glow_text(text.as_bytes(), &mut out).unwrap();
        assert!(n != 0 && n == cap, "the lit shader's emission");
        *text = String::from_utf8(out).unwrap();
    }
    fn sync(&mut self, changes: &Changes<'_>) -> Vec<(Owner, Solid)> {
        let mut again = vec![];
        for (owner, glow) in changes.of::<Glow>() {
            let track = glow.map(|g| &g.emissive);
            if let Some(t) = track {
                check(t);
            }
            if let Some(solid) = self.update(owner, 1, track, None) {
                again.push((owner.clone(), solid));
            }
        }
        again
    }
    fn solid(&mut self, owner: &Owner, solid: Option<&Solid>) {
        self.update(owner, 2, None, solid);
    }
    fn has(&self, owner: &Owner) -> bool {
        let pos = k::g3_glow_find(&self.bank, &self.pool, &key(owner)).unwrap();
        k::g3_glow_has(pos, &self.bank).unwrap()
    }
    fn write(&self, owner: &Owner, payload: &mut [u8]) {
        let pos = k::g3_glow_find(&self.bank, &self.pool, &key(owner)).unwrap();
        assert!(k::g3_glow_write(pos, &self.bank, payload).unwrap());
    }
}
