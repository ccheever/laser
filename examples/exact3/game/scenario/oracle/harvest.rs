trait ScRecord {
    fn sc_record<G: exact_game_core::Game>(&self) -> exact_game_scenario::Report;
}
impl ScRecord for exact_game_scenario::Scenario {
    fn sc_record<G: exact_game_core::Game>(&self) -> exact_game_scenario::Report {
        let report=self.run::<G>();
        let data=frame(&report);
        let mut row=vec![report.passed() as u8];
        row.extend((u32::try_from(data.len()).expect("length exceeds field width")).to_le_bytes());
        row.extend(&data);
        row.extend(report.bytes());
        use std::fmt::Write;
        let mut encoded=String::new();
        for b in row { write!(encoded,"{b:02x}").unwrap(); }
        println!("SC_VECTOR report {encoded}");
        report
    }
}
