impl Locations {
    fn resolve<T>(
        self, pair: [Option<T>; 2], required: bool,
    ) -> Result<Option<(&'static str, T)>, String> {
        let flags = [pair[0].is_some(), pair[1].is_some(), required];
        let answer = self.original_resolve(pair, required);
        let code = match &answer {
            Ok(None) => 0,
            Ok(Some((s, _))) if *s == self.0[0] => 1,
            Ok(Some(_)) => 2,
            Err(s) if s.ends_with("neither exists") => 3,
            Err(s) if s.ends_with("both exist") => 4,
            Err(s) => panic!("{s}"),
        };
        super::lo_replay_capture(serde_json::json!(["resolve",flags,code]));
        answer
    }
}

#[test]
fn oracle_presence() {
    for i in 0..8 {
        let _ = RECORD_PATHS.resolve([(i&1!=0).then_some(()), (i&2!=0).then_some(())], i&4!=0);
    }
}
