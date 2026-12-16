
#[test]
fn te_record_break_cursor() {
    let mut work=crate::work::Work::default();
    let rows=crate::work::finish(tokens("a\u{301} b\r\n字 12.3", |_| true, &mut work));
    let mut state=BreakState::default();
    let mut values=Vec::new();
    for (i,&(byte,t)) in rows.iter().enumerate() {
        let allowed=state.allows(t,rows.get(i+1).map(|v|v.1),rows.get(i+2).map(|v|v.1));
        values.extend([byte,t.ch as usize,t.class as usize,t.zwj_end as usize,allowed as usize]);
        state.push(t);
        assert_eq!(state.last,Some(t));
    }
    assert!(!values.is_empty());
    // The lead's latest integrated path skips the paged last-element
    // operations. Compare both sides of the page transition explicitly.
    let mut parts=crate::work::Parts::default();
    assert!(parts.last().is_none());
    for i in 0..257usize {
        parts.push(i);
        values.push(*parts.last().unwrap());
    }
    *parts.get_mut(256)=7;
    values.push(*parts.last().unwrap());
    values.push(parts.pop().unwrap());
    // Stock leaves the current page empty until the next pop.
    assert!(parts.last().is_none());
    values.push(parts.pop().unwrap());
    values.push(*parts.last().unwrap());
    println!("BREAK_CURSOR {values:?}");
}
