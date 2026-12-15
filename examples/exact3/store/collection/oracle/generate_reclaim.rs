pub(super) fn generated(r: &mut crate::Stream, i: usize) {
    let generation = r.next();
    let version = if i % 5 == 0 { generation } else { r.next() };
    let mut key = [r.next().to_be_bytes(), version.to_be_bytes()].concat();
    let mut value = Cover {
        generation: if i % 3 == 0 { version } else { r.next() },
        loaded: i % 2 == 1,
    }
    .encode();
    if r.pick(3) == 0 {
        r.alter(&mut key, i)
    }
    if r.pick(2) == 0 {
        r.alter(&mut value, i)
    }
    let mut out = [0];
    let code = crate::k::col_find_cut(&key, &value, generation, &mut out);
    let expected = match find(key.clone(), value.clone(), generation) {
        Ok(Search::After(_)) => 1,
        Ok(Search::Found(c)) => {
            assert_eq!(out[0], c.generation, "cut {key:?} {value:?} {generation}");
            2
        }
        Err(Refusal::DamagedStore) => 0,
        Err(e) => panic!("cut {key:?} {value:?} {generation} {e:?}"),
    };
    assert_eq!(code, Ok(expected), "cut {key:?} {value:?} {generation}");
}
