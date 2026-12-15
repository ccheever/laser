mod k {
    include!(env!("PORT_ABI"));
}
use exact_game_audio::{encode, Audio, AudioCommand, AudioKind, Batch, Commands, Ledger, VoiceKey};
use exact_game_core::{Entity, Revision, Sim, Tick};
use exact_game_session::{Entry, Reader, Unread};
pub struct Sound {
    readers: [Reader; 1],
    bank: Vec<u8>,
    state: [u64; 10],
    stream: [u64; 9],
    places: Vec<u64>,
    pub output: Vec<u8>,
    pub counts: [u64; 6],
    pub ledger: Ledger,
}
impl Sound {
    pub fn new(audio: &Audio, reader: Reader) -> Self {
        let mut state = [0; 10];
        let mut counts = [0; 6];
        k::snd_init(&mut state, &mut counts, 0).unwrap();
        Self {
            readers: [reader],
            bank: audio.encode(),
            state,
            stream: [0; 9],
            places: Vec::new(),
            output: vec![],
            counts,
            ledger: Ledger::new(),
        }
    }
    pub fn reader(&self) -> &Reader {
        &self.readers[usize::try_from(k::snd_reader(&self.state).unwrap()).unwrap()]
    }
    pub fn sounds(&mut self) {
        self.output.resize(self.bank.len(), 0);
        let len = k::snd_copy(&self.bank, &mut self.output).unwrap();
        self.output.truncate(len as usize);
    }
    pub fn open(&mut self, rate: u32) {
        k::snd_open(&mut self.state, rate).unwrap();
    }
    pub fn close(&mut self) {
        if k::snd_close(&mut self.state).unwrap() {
            self.places = Vec::new();
        }
    }
    pub fn take(&mut self, sim: &Sim, unread: Unread<'_>) {
        let s = &mut self.state;
        if k::snd_take(
            s,
            &mut self.counts,
            unread.history,
            unread.lost,
            sim.tick().0,
            sim.world().hz(),
        )
        .unwrap()
            == 2
        {
            k::snd_begin(s, &self.counts, &mut self.stream).unwrap();
            self.places = Vec::new();
            self.ledger.clear();
        }
        let delivery = |now| {
            Commands::from_delivery(unread.entries.iter().filter_map(|e| match e {
                Entry::Out { history, out } if k::snd_entry(s, true, *history, now).unwrap() => {
                    Some(out)
                }
                _ => None,
            }))
        };
        let plays = delivery(true);
        if !k::snd_accept(
            s,
            &mut self.counts,
            u64::try_from(delivery(false).len()).unwrap(),
            u64::try_from(plays.len()).unwrap(),
            sim.is_paused(),
        )
        .unwrap()
        {
            self.output.clear();
            return;
        }
        for p in &plays {
            if k::snd_record(&mut self.counts, matches!(p.kind, AudioKind::Play { .. })).unwrap() {
                let AudioKind::Play { key, .. } = p.kind else {
                    unreachable!()
                };
                self.ledger.push(key);
            }
        }
        let read = sim.world();
        let placed: Vec<_> = self
            .places
            .iter()
            .map(|&id| Entity {
                index: (id >> 32) as u32,
                generation: id as u32,
            })
            .collect();
        let mut groups = [
            Commands::from_looks(sim.looks(), s[6], &read),
            Commands::from_poses(sim.looks(), Revision(s[7]), &read, &placed),
            plays,
        ];
        let order = k::snd_finish(
            s,
            &mut self.counts,
            sim.looks().serial(),
            read.revision().0,
            self.ledger.beyond(),
        )
        .unwrap()
        .to_le_bytes();
        let mut commands: Vec<_> = order[..3]
            .iter()
            .flat_map(|&i| std::mem::take(&mut groups[i as usize]))
            .collect();
        let mut room = [0; 2];
        assert!(k::snd_room(&self.stream, commands.len().try_into().unwrap(), &mut room).unwrap());
        self.places.resize(usize::try_from(room[0]).unwrap(), 0);
        let mut undo = vec![0; usize::try_from(room[1]).unwrap()];
        let mut rows = vec![0; commands.len() * 32];
        for (row, cmd) in rows.chunks_exact_mut(32).zip(&commands) {
            let (tag, key, placed) = match cmd.kind {
                AudioKind::Start { key, voice } => (1, Some(key), voice.place.is_some()),
                AudioKind::Change { key, voice } => (2, Some(key), voice.place.is_some()),
                AudioKind::Stop { key } => (3, Some(key), false),
                AudioKind::Rebuild => (4, None, false),
                _ => (0, None, false),
            };
            row[2] = tag;
            match key {
                Some(VoiceKey::Entity(e)) => {
                    row[4] = u64::from(e.index) << 32 | u64::from(e.generation)
                }
                Some(VoiceKey::Instance(id)) => {
                    row[3] = 1;
                    row[4] = id;
                }
                None => {}
            }
            row[23] = placed as u64;
        }
        let mut h = [0; 5];
        let mut prefix = [0; 32];
        match k::snd_batch(
            &mut self.stream,
            &mut self.places,
            &mut undo,
            &rows,
            &mut h,
            &mut prefix,
        )
        .unwrap()
        {
            0 => {}
            1 => commands.insert(0, AudioCommand::at(Tick(prefix[0]), AudioKind::History)),
            _ => panic!("insufficient stream backing"),
        }
        self.places.truncate(usize::try_from(self.stream[6]).unwrap());
        self.output = encode(&Batch {
            history: h[0],
            rate: u32::try_from(h[2]).unwrap(),
            hz: u32::try_from(h[3]).unwrap(),
            first: h[4],
            commands,
        });
    }
}
