use exact_game_core::{data::LoadReport, Content, Game, Identity, Sim};
mod k {
    include!(env!("PORT_ABI"));
}

#[derive(Clone)]
pub struct Fixture<'a> {
    pub save: &'a [u8],
    pub report: LoadReport,
    pub drive: fn(&mut Sim),
    pub hash: u64,
}

pub fn check<G: Game>(fixtures: &[Fixture<'_>], source: Option<&Content>) -> Result<(), String> {
    let words = fixtures
        .len()
        .checked_mul(2)
        .and_then(|n| n.checked_add(5))
        .filter(|&n| u32::try_from(n).is_ok())
        .ok_or("too many kept fixtures")?;
    let mut state = vec![0; words];
    let mut registration = None;
    let mut ids = None;
    let mut plain = None;
    let mut loaded = None;
    let mut again = None;
    let mut resaved = Vec::new();
    let mut request = 0;
    loop {
        let i = state[1] as usize;
        let mut a = 0;
        let mut b = 0;
        let mut x = Vec::new();
        let mut y = Vec::new();
        let mut migrated = Vec::new();
        let mut status = 0;
        let mut error = String::new();
        let mut identity = Identity::default();
        let fixture = || &fixtures[i];
        let saved = || Identity {
            logic: state[5 + 2 * i],
            content: state[6 + 2 * i],
        };
        match request {
            0 => a = fixtures.len() as u64,
            1 | 12 => {
                let bytes = if request == 1 {
                    fixture().save
                } else {
                    &resaved
                };
                let head = k::gc_saves_head(&bytes[..bytes.len().min(28)]).unwrap();
                a = head.logic;
                b = head.content;
                if head.code != 0 {
                    use exact_game_core::{data::DecodeError, LoadError};
                    status = 1;
                    error = match head.code {
                        1 => LoadError::NotASave,
                        2 => LoadError::Version {
                            saved: head.version,
                        },
                        3 => LoadError::Decode(DecodeError::End {
                            at: head.at as usize,
                        }),
                        _ => unreachable!(),
                    }
                    .to_string();
                }
            }
            2 => {
                let reg = registration.get_or_insert_with(G::registration);
                let iter = ids.get_or_insert_with(|| {
                    reg.continued_identities().collect::<Vec<_>>().into_iter()
                });
                match iter.next() {
                    Some(id) => {
                        identity = id;
                        a = id.logic;
                        b = id.content;
                    }
                    None => {
                        status = 2;
                        a = source.is_some() as u64;
                    }
                }
            }
            3 | 4 => {
                let result = if request == 3 {
                    Sim::load_with::<G>(fixture().save, source.unwrap())
                } else {
                    Sim::load::<G>(fixture().save)
                };
                match result {
                    Ok(s) => plain = Some(s),
                    Err(e) => {
                        status = 1;
                        error = e.to_string();
                    }
                }
            }
            5 | 13 => match Sim::load_reported_with::<G>(
                if request == 5 {
                    fixture().save
                } else {
                    &resaved
                },
                source,
            ) {
                Ok(pair) => {
                    if request == 5 {
                        loaded = Some(pair)
                    } else {
                        again = Some(pair)
                    }
                }
                Err(e) => {
                    status = 1;
                    error = e.to_string();
                }
            },
            6 => {
                x = plain.as_ref().unwrap().save();
                y = loaded.as_ref().unwrap().0.save();
            }
            7 => {
                a = plain.as_ref().unwrap().hash();
                b = loaded.as_ref().unwrap().0.hash();
            }
            8 => {
                x = format!("{:?}", loaded.as_ref().unwrap().1).into_bytes();
                y = format!("{:?}", fixture().report).into_bytes();
            }
            9 => (fixture().drive)(&mut loaded.as_mut().unwrap().0),
            10 => {
                a = loaded.as_ref().unwrap().0.hash();
                b = fixture().hash;
            }
            11 => {
                resaved = loaded.as_ref().unwrap().0.save();
                match G::registration().continuation_target(saved()) {
                    Some(id) => {
                        a = id.logic;
                        b = id.content;
                    }
                    None => status = 2,
                }
            }
            14 => {
                let (s, r) = again.take().unwrap();
                a = s.hash();
                b = fixture().hash;
                migrated = r.records.iter().map(|r| r.migrated).collect();
                if source.is_some() {
                    status = 3;
                }
                loaded = None;
                plain = None;
            }
            _ => unreachable!(),
        }
        request = k::gsc_check(&mut state, status, a, b, &x, &y, &migrated).unwrap();
        let detail = match request {
            0 => return Ok(()),
            1..=14 => continue,
            100 | 101 => error.into_bytes(),
            102 => format!("{identity:?}").into_bytes(),
            104 => x,
            106 => format!(
                "{:?}",
                Identity {
                    logic: state[3],
                    content: state[4]
                }
            )
            .into_bytes(),
            _ => Vec::new(),
        };
        let bytes = detail
            .len()
            .checked_add(160)
            .filter(|&n| u32::try_from(n).is_ok())
            .ok_or("save diagnostic exceeds the byte loan")?;
        let mut dst = vec![0; bytes];
        let n = k::gsc_message(request, &detail, a, b, &mut dst).unwrap();
        assert!(n > 0);
        dst.truncate(n as usize);
        return Err(String::from_utf8(dst).unwrap());
    }
}
