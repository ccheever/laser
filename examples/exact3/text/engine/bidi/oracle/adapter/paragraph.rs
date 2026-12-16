extern crate te_direction;

struct AsciiBidi;
const ASCII_BIDI: AsciiBidi = AsciiBidi;
impl core::ops::Index<usize> for AsciiBidi {
    type Output = C;
    fn index(&self, byte: usize) -> &C {
        &TE_CLASSES[engine_k::tt_bidi_class(byte.try_into().unwrap()).unwrap() as usize]
    }
}
fn ascii_bidi_bracket(byte: u8) -> Option<(u8, BidiBracketType)> {
    let pair = engine_k::tt_bidi_bracket(byte.into()).unwrap();
    let kind = match pair & 3 {
        1 => BidiBracketType::Open,
        2 => BidiBracketType::Close,
        _ => return None,
    };
    Some(((pair >> 2) as u8, kind))
}

pub(crate) async fn resolve_steps(
    text: &str, requested: Option<u8>, seed: Option<&Checkpoint>,
    want: bool, compact: bool, work: &mut crate::work::Work,
) -> Paragraph {
    let mut job = te_direction::host::Session::new(1).unwrap();
    job.create(0).unwrap();
    let base = seed.map(|c|c.base).or(requested);
    let requested=match base {None=>255,Some(255)=>256,Some(b)=>u32::from(b)};
    // Keep integral ASCII charge blocks and complete UTF-8 scalars in a loan.
    let page=|at:usize| {
        let end=text.floor_char_boundary((at + (1<<20)).min(text.len()));
        &text.as_bytes()[at..end]
    };
    let mut at=0;
    loop {
        let bytes=page(at);
        assert!(job.start(0,bytes,text.len() as u64,requested,
        seed.map_or(255,|c|c.strong as u32),want,compact,work.can_wait_for_shaping,work.steps).unwrap());
        at+=bytes.len();
        if at==text.len(){break}
    }
    let mut p=Paragraph {base:0,original:Vec::new(),classes:Vec::new(),levels:Vec::new(),checkpoints:Vec::new()};
    at=0;
    loop {
        let bytes=page(at);
        let status = job.poll(0,bytes).unwrap();
        work.steps = job.steps(0).unwrap();
        match status {
            0 => {publish(&mut job,&mut p);return p}
            4 => {publish(&mut job,&mut p);at+=bytes.len();}
            1 => crate::work::checkpoint().await,
            2 => at+=bytes.len(),
            3 => at=0,
            -4 => panic!("assertion failed: base <= 1"),
            e => panic!("directional analysis refused {e}"),
        }
    }
}

fn publish(job:&mut te_direction::host::Session,p:&mut Paragraph) {
    let mut meta = [0;3];
    assert!(job.summary(0,&mut meta).unwrap());
    let [base,n,m] = meta;
    p.base=base as u8;
    p.original.reserve(n as usize);
    p.classes.reserve(n as usize);
    p.levels.reserve(n as usize);
    p.checkpoints.reserve(m as usize);
    let mut page = [0;256];
    for first in (0..n).step_by(256) {
        let values = &mut page[..(n-first).min(256) as usize];
        assert!(job.read(0,first,values).unwrap());
        for &v in values.iter() {
            p.original.push(TE_CLASSES[(v & 255) as usize]);
            p.classes.push(TE_CLASSES[((v >> 8) & 255) as usize]);
            let level = (v >> 16) as u8;
            p.levels.push((level!=255).then_some(level));
        }
    }
    for i in 0..m {
        let mut row = [0;6];
        assert!(job.checkpoint(0,i,&mut row).unwrap());
        p.checkpoints.push(Checkpoint {
            byte: (u64::from(row[5])<<32 | u64::from(row[0])) as usize, base: row[1] as u8, strong: TE_CLASSES[row[2] as usize],
            level: row[3] as u8, resolved: TE_CLASSES[row[4] as usize],
        });
    }
}
