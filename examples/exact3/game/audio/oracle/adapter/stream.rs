use crate::{k, rows};
#[cfg(test)]
pub(crate) fn div_u32(n: u128, d: u32) -> u128 {
    let w = k::ga_div32((n >> 64) as _, n as _, d).unwrap();
    assert_eq!(w.valid, 1);
    (w.hi as u128) << 64 | w.lo as u128
}
#[cfg(test)]
pub(crate) fn div_ceil_u64(n: u128, d: u64) -> u128 {
    let w = k::ga_ceil64((n >> 64) as _, n as _, d).unwrap();
    assert_eq!(w.valid, 1);
    (w.hi as u128) << 64 | w.lo as u128
}
#[derive(Clone, Debug, Default)]
pub struct Stream {
    state: [u64; 9],
    places: Vec<u64>,
    undo: Vec<u64>,
    view: Vec<Entity>,
}
impl Stream {
    pub fn begin(history: u64, at: Tick, rate: u32, hz: u32) -> Self {
        let mut s = Self::default();
        k::ga_stream_begin(&mut s.state, history, at.0, rate, hz).unwrap();
        s
    }
    pub fn batch(&mut self, commands: impl IntoIterator<Item = AudioCommand>) -> Batch {
        let mut commands: Vec<_> = commands.into_iter().collect();
        let mut request = [0; 2];
        assert!(k::ga_stream_room(
            &self.state,
            commands.len().try_into().unwrap(),
            &mut request
        )
        .unwrap());
        let words: Vec<_> = commands.iter().flat_map(rows::row).collect();
        self.places.resize(request[0].try_into().unwrap(), 0);
        self.undo.resize(request[1].try_into().unwrap(), 0);
        let mut h = [0; 5];
        let mut prefix = [0; 32];
        match k::ga_batch_finish(
            &mut self.state,
            &mut self.places,
            &mut self.undo,
            &words,
            &mut h,
            &mut prefix,
        )
        .unwrap()
        {
            1 => commands.insert(0, rows::command(&prefix)),
            0 => (),
            _ => unreachable!(),
        }
        self.view.clear();
        self.view.extend(
            self.places[..self.state[6] as usize]
                .iter()
                .copied()
                .map(rows::entity),
        );
        Batch {
            history: h[0],
            first: h[4],
            rate: h[2] as _,
            hz: h[3] as _,
            commands,
        }
    }
    pub fn retry(
        &mut self,
        refused: &Batch,
        instead: impl IntoIterator<Item = AudioCommand>,
    ) -> Batch {
        let at = refused.commands.first().map_or(0, |c| c.at.0);
        assert!(
            k::ga_retry(
                &mut self.state,
                &mut self.places,
                &self.undo,
                refused.history,
                refused.first,
                at,
                refused.commands.len().try_into().unwrap()
            )
            .unwrap(),
            "retry a refused batch before making the next"
        );
        self.batch(instead)
    }
    pub fn placed(&self) -> &[Entity] {
        let n = k::ga_placed_extent(&self.state, self.view.len() as u64).unwrap();
        assert_ne!(n, u32::MAX);
        &self.view[..n as usize]
    }
    #[cfg(debug_assertions)]
    pub fn seeded(mut self, seed: Fault) -> Self {
        k::ga_seed_stream(&mut self.state, seed as u32 + 1).unwrap();
        self
    }
}
