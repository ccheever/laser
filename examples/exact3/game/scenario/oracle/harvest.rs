trait ScRecord {
    fn sc_record<G: exact_game_core::Game>(&self) -> exact_game_scenario::Report;
}
impl ScRecord for exact_game_scenario::Scenario {
    fn sc_record<G: exact_game_core::Game>(&self) -> exact_game_scenario::Report {
        let report=self.run::<G>();
        let mut data=frame(&report);
        data.extend((data.len() as u32).to_le_bytes());
        let mut row=vec![report.passed() as u8];
        row.extend(((data.len()-4) as u32).to_le_bytes());
        row.extend(&data[..data.len()-4]);
        row.extend(report.bytes());
        use std::fmt::Write;
        let mut encoded=String::new();
        for b in row { write!(encoded,"{b:02x}").unwrap(); }
        println!("SC_VECTOR report {encoded}");
        report
    }
}
