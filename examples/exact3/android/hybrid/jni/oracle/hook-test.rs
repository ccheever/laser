// Exercise the real pre-open continuation without constructing a Java VM.
#[cfg(test)]
pub(crate) fn ah_refuse_before_open(app: &AndroidApp) {
    for kind in [2u32, 3] {
        let mut calls = 0;
        let result = Session::new_in_app_with_hook(
            app, 10 + u64::from(kind), false, false, "/", None, None, None,
            Viewport { width: 390., height: 844., font: 16. },
            SafeAreaInsets::default(), crate::FixedMeasure, || {},
            /*kind*/
            |_| {
                calls += 1;
                Err("fixture refused before open".into())
            },
        );
        assert_eq!(calls, 1);
        assert_eq!(result.err().as_deref(), Some("fixture refused before open"));
    }
}
