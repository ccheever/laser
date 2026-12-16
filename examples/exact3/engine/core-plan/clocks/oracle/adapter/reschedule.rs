pub(super) fn reschedule_live(
    port: &port::Port,
    index: usize,
    row: &TimersRow,
    slot: &mut TimerSlot,
    nominal: f64,
    done: f64,
    cutoff: f64,
) {
    let (mut words, _) = port.timer_view(index);
    assert_eq!(
        k::cp_reschedule_live(
            flags(row),
            row.interval_ms,
            nominal,
            done,
            cutoff,
            &mut words
        ),
        Ok(0)
    );
    port.timer_adjust(index, &words);
    slot.project(words);
}
