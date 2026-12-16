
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
    println!("BREAK_CURSOR {values:?}");
}
