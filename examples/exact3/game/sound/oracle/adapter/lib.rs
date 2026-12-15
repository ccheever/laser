mod k {
    include!(env!("PORT_ABI"));
}
use exact_game_audio::{encode, Audio, AudioKind, Commands, Ledger, Stream};
use exact_game_core::{Revision, Sim, Tick};
use exact_game_session::{Entry, Reader, Unread};
pub struct Sound {
    readers: [Reader; 1],
    bank: Vec<u8>,
    state: [u64; 10],
    stream: Option<Stream>,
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
            stream: None,
            output: vec![],
            counts,
            ledger: Ledger::new(),
        }
    }
    pub fn reader(&self) -> &Reader {
        &self.readers[k::snd_reader(&self.state).unwrap() as usize]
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
            self.stream = None;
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
            self.stream = Some(Stream::begin(
                self.counts[1],
                Tick(s[8]),
                s[1] as u32,
                s[9] as u32,
            ));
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
            delivery(false).len() as u64,
            plays.len() as u64,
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
        let stream = self.stream.as_mut().unwrap();
        let mut groups = [
            Commands::from_looks(sim.looks(), s[6], &read),
            Commands::from_poses(sim.looks(), Revision(s[7]), &read, stream.placed()),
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
        self.output = encode(
            &stream.batch(
                order[..3]
                    .iter()
                    .flat_map(|&i| std::mem::take(&mut groups[i as usize])),
            ),
        );
    }
}
