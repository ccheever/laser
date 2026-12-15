use super::{bits, entity, fields, flags, LinkRule, Links};
use crate::data::{DecodeError, Reader};
use crate::tree_abi as k;
use crate::World;
use exact_game_store::Entity;

pub(crate) fn relation(w: &World, r: &mut Reader) -> Result<Vec<(u32, Links)>, DecodeError> {
    let size = k::gc_tree_relation(r.rest(), &mut []).unwrap();
    if size.status == 1 {
        let at = r.position();
        r.take(size.offset as usize)?;
        return Err(match size.code {
            1 => DecodeError::End {
                at: r.position() + r.rest().len(),
            },
            2 => DecodeError::Invalid {
                at,
                what: "a count within the bytes",
            },
            _ => DecodeError::Invalid {
                at,
                what: "a relation run",
            },
        });
    }
    let mut ids = vec![0; size.count as usize];
    let plan = k::gc_tree_relation(r.rest(), &mut ids).unwrap();
    assert_eq!(plan.status, 0);
    r.take(plan.offset as usize)?;
    let ty = crate::data::fnv1a(b"exact.links");
    let tags = r
        .saved_fields(ty)
        .map(|t| t.iter().map(|f| f.tag).collect::<Vec<_>>());
    let mut rows = Vec::with_capacity(ids.len());
    for id in ids {
        let mut words = [0; 6];
        let decoded = k::gc_tree_decode(
            r.rest(),
            tags.as_deref().unwrap_or(&[0, 1, 2, 3, 4]),
            &mut words,
        )
        .unwrap();
        let at = r.position() + decoded.at as usize;
        let tag = decoded.tag;
        r.take(decoded.pos as usize)?;
        match decoded.code {
            0 => {}
            1 => return Err(DecodeError::End { at }),
            2 => return Err(DecodeError::Invalid { at, what: "a bool" }),
            3 => return Err(DecodeError::UnknownField { ty, tag }),
            4 => return Err(DecodeError::MissingField { ty, tag }),
            _ => unreachable!(),
        }
        let field = |i: usize| (words[5] & (1u64 << i) != 0).then(|| super::unpack(words[i]));
        rows.push((
            id,
            Links {
                parent: field(0),
                prev: field(1),
                next: field(2),
                first: field(3),
                last: field(4),
            },
        ));
    }
    w.hier.count(|c| c.checked += plan.checked);
    Ok(rows)
}

pub(crate) fn check(w: &World, saved: &[(u32, Links)]) -> Result<(), (Entity, LinkRule)> {
    let mut words = Vec::with_capacity(saved.len() * 7);
    for &(i, row) in saved {
        words.push(bits(w.store.at(i)));
        let mut dead = 0;
        for (j, id) in fields(row).into_iter().enumerate() {
            words.push(bits(id));
            if id.is_some_and(|e| !w.store.alive(e)) {
                dead |= 1 << j;
            }
        }
        words.push(dead);
    }
    let mut reached = vec![0; saved.len()];
    let pages = w.store.pages::<Links>().len();
    let r = k::gc_tree_check(&words, &mut reached, flags(&w.hier), pages as u64).unwrap();
    w.hier.count(|c| c.checked += r.checked);
    let rule = match r.rule {
        0 => return Ok(()),
        1 => LinkRule::Dead(super::unpack(r.dead)),
        2 => LinkRule::NotReciprocal,
        3 => LinkRule::NotAnEnd,
        4 => LinkRule::NotInItsParentsList,
        5 => LinkRule::Cycle,
        7 => panic!("a load's store holds rows of live entities alone"),
        _ => panic!("invalid hierarchy loan"),
    };
    Err((entity(r.entity).unwrap(), rule))
}
