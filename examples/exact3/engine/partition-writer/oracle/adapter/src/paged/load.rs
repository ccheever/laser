use super::{PageAck, PageCommit, PageRefusal, Refusal};
use exact_collection::Checkpoint;

pub(super) enum Advance {
    Retry(Checkpoint),
    Stage(Checkpoint),
}

#[cfg(test)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum AdmitSeed {
    #[default]
    None,
    RetryByRows,
    RefuseStaged,
}

use crate::ffi;
pub(super) fn advance(
    saved: Option<Checkpoint>,
    input: &PageCommit,
    live: bool,
    #[cfg(test)] seed: AdmitSeed,
) -> Result<Advance, PageRefusal> {
    let c = saved.unwrap_or(Checkpoint::new(0, 0, false, [0; 32]));
    let mut x = [
        saved.is_some() as u64,
        c.id,
        c.page as u64,
        c.next as u64,
        input.load_id.is_some() as u64,
        input.load_id.unwrap_or(0),
        input.page as u64,
        input.final_page as u64,
        input.next_token.is_some() as u64,
        live as u64,
        0,
        0,
        0,
        0,
        0,
    ];
    #[cfg(test)]
    if seed == AdmitSeed::RetryByRows
        && saved.is_some()
        && input.load_id.is_none()
        && input.page == 1
        && c.page == 1
        && c.matches_rows(&input.rows)?
    {
        return Ok(Advance::Retry(c));
    }
    let mut rc = ffi::pw_advance(&mut x).unwrap();
    if rc == 7 {
        use exact_collection_api::Wire;
        let mut wire = Vec::new();
        let mut state = [0; 9];
        let mut tail = [0; 64];
        let encoded = input.rows.iter().try_for_each(|r| {
            wire.clear();
            r.write(&mut wire)?;
            for bytes in wire.chunks(65536) {
                ffi::pw_feed(&mut state, &mut tail, bytes, &c.rows, false).unwrap();
            }
            Ok::<_, exact_collection_api::Invalid>(())
        });
        x[10] = match encoded {
            Ok(()) => ffi::pw_feed(&mut state, &mut tail, &[], &c.rows, true).unwrap(),
            Err(_) => 3,
        };
        rc = ffi::pw_advance(&mut x).unwrap();
    }
    #[cfg(test)]
    if seed == AdmitSeed::RefuseStaged
        && rc == 2
        && c.next
        && c.id > 1
        && input.load_id == Some(c.id)
        && input.page < c.page
        && (live || input.page != 1)
    {
        return Err(Refusal::StatePrecondition.into());
    }
    match rc {
        1 => Ok(Advance::Retry(c)),
        2 => Ok(Advance::Stage(Checkpoint::new(
            x[11],
            u32::try_from(x[12]).unwrap(),
            x[13] != 0,
            [0; 32],
        ))),
        3 => Err(Refusal::StatePrecondition.into()),
        4 => Err(PageRefusal::DifferentRows),
        5 => Err(Refusal::Exhausted.into()),
        6 => Err(Refusal::WrongPage.into()),
        8 => Err(Refusal::WrongShape.into()),
        _ => unreachable!(),
    }
}

pub(super) fn ack(saved: Checkpoint, seq: u64) -> PageAck {
    let mut x = [0; 15];
    x[11] = saved.id;
    x[12] = saved.page as u64;
    x[13] = saved.next as u64;
    ffi::pw_ack(&mut x, seq).unwrap();
    PageAck {
        head: super::head(x[14]),
        load_id: x[11],
        page: u32::try_from(x[12]).unwrap(),
        final_page: x[13] != 0,
    }
}
