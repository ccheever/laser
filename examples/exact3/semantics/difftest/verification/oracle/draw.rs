        let authored = self.authored.get(id).map_or(&[][..], Vec::as_slice);
        let mut i=0;
        match crate::dt_ffi::dt_walk_draw(visit as u64, authored.len() as u64, self.literals.len() as u64, &mut i).unwrap() {
            1=>authored[i as usize].clone(),
            2=>self.literals[i as usize].clone(),
            0=>crate::gen::input(rng),
            _=>unreachable!(),
        }
