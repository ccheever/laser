
#[test]
fn harvest_counter() {
    let bytes=(0..scenario_drive_len()).map(|i|scenario_drive_byte(i) as u8).collect::<Vec<_>>();
    record_vector("example",&bytes);
    let mut sim=Sim::new::<Counter>((),5,Identity::default()).unwrap();
    for _ in 0..7 {
        let mut row=sim.world().resource::<Count>().0.to_le_bytes().to_vec();
        sim.step(1);
        row.extend(sim.world().resource::<Count>().0.to_le_bytes());
        record_vector("advance",&row);
    }
}
