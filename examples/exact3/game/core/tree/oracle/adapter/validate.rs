use super::{bits, entity, fields, flags, LinkRule, Links};
use crate::data::{DecodeError, Reader};
use crate::tree_abi as k;
use crate::{Data, World};
use exact_game_store::Entity;

pub(crate) fn relation(w: &World, r: &mut Reader) -> Result<Vec<(u32, Links)>, DecodeError> {
    let size = k::gc_tree_relation(r.rest(), &mut []).unwrap();
    if size.status == 1 {
        return Err(DecodeError::Invalid { at:r.position(), what:"a relation run" });
    }
    let mut ids = vec![0; size.count as usize];
    let plan = k::gc_tree_relation(r.rest(), &mut ids).unwrap();
    assert_eq!(plan.status, 0);
    r.take(plan.offset as usize)?;
    let rows = ids.into_iter().map(|i| Ok((i, Links::decode(r)?))).collect::<Result<_,DecodeError>>()?;
    w.hier.count(|c| c.checked += plan.checked);
    Ok(rows)
}

pub(crate) fn check(w: &World, saved: &[(u32, Links)]) -> Result<(), (Entity, LinkRule)> {
    let mut words = Vec::with_capacity(saved.len()*7);
    for &(i,row) in saved {
        words.push(bits(w.store.at(i)));
        let mut dead = 0;
        for (j,id) in fields(row).into_iter().enumerate() {
            words.push(bits(id));
            if id.is_some_and(|e| !w.store.alive(e)) { dead |= 1<<j; }
        }
        words.push(dead);
    }
    let mut reached=vec![0;saved.len()];
    let pages=w.store.pages::<Links>().len();
    let r=k::gc_tree_check(&words,&mut reached,flags(&w.hier),pages as u64).unwrap();
    w.hier.count(|c|c.checked+=r.checked);
    let rule=match r.rule {
        0=>return Ok(()),
        1=>LinkRule::Dead(entity(r.dead).unwrap()),
        2=>LinkRule::NotReciprocal,
        3=>LinkRule::NotAnEnd,
        4=>LinkRule::NotInItsParentsList,
        5=>LinkRule::Cycle,
        _=>panic!("invalid hierarchy loan"),
    };
    Err((entity(r.entity).unwrap(),rule))
}
