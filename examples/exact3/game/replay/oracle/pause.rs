mod claim {
    use exact_game_core::data::{self, Reader, Shape, Writer};
    use exact_game_core::Data;
    include!("original_pause.rs");
    pub fn sample() {
        let shape = Args::shape();
        let mut w = Writer::new();
        shape.encode(&mut w);
        let base = Args {
            count: 12,
            write: 3,
            paused: false,
        };
        let was = data::encode(&base);
        let mut invalid = was.clone();
        *invalid.last_mut().unwrap() = 2;
        for now in [
            was.clone(),
            data::encode(&Args {
                paused: true,
                ..base
            }),
            data::encode(&Args { count: 11, ..base }),
            data::encode(&Args { write: 2, ..base }),
            was[..8].to_vec(),
            [&was[..], &[0]].concat(),
            invalid,
        ] {
            for index in [0, 1, 2, 3] {
                let mut buf = Writer::new();
                buf.u32(index);
                buf.bool(pause_only(&shape, Some(index), &was, &now));
                buf.bytes(w.as_bytes());
                buf.bytes(&was);
                buf.raw(&now);
                super::vector("pause", buf.as_bytes());
            }
        }
    }
}
