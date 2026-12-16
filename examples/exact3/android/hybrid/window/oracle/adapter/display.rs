mod plan_diagnostic {
    use exact_plan::{CodeError, PlanError};
    mod k {
        include!(concat!(env!("AH_ADAPTER"), "/displayabi/display.rs"));
        #[link(name = "ahdisplay", kind = "static")]
        extern "C" {}
    }
    // PLAN_LABELS
    pub(super) fn message(error: PlanError) -> String {
        #[cfg(test)]
        if std::env::var("AH_SKIP").as_deref() == Ok("plan_semantics_display") {
            return String::new();
        }
        let (words, [a, b, c]) = project_error(&error);
        let write = |dst: &mut [u8]| {
            k::plan_semantics_display(&words, a.as_bytes(), b.as_bytes(), c.as_bytes(), dst)
                .unwrap()
        };
        let mut bytes = vec![0; 128];
        let n = write(&mut bytes);
        assert_ne!(n, u32::MAX);
        if n as usize > bytes.len() {
            bytes.resize(n as usize, 0);
            assert_eq!(write(&mut bytes), n);
        }
        bytes.truncate(n as usize);
        #[cfg(test)]
        if std::env::var_os("AH_WINDOW_PROBE").is_some() {
            eprintln!("WINDOW_RETURN[plan_semantics_display]");
        }
        String::from_utf8(bytes).unwrap()
    }
}
