pub(crate) fn report_to(env: &Env<'_>, activity: JObject<'_>) -> Result<LaunchStatus> {
    let vm = env.get_java_vm()?;
    let target = env.new_weak_ref(activity)?;
    Ok(Arc::new(move |result| {
        let reason = result.err();
        let step = |i, ok| ash::ash_status(i, ok, reason.is_some()).unwrap();
        assert_eq!(step(0, true), 1);
        let _ = vm.attach_current_thread_for_scope(|env| -> Result<()> {
            assert_eq!(step(1, true), 2);
            let activity = target.upgrade_local(env)?;
            let failure = match step(2, activity.is_some()) {
                0 => return Ok(()),
                3 => {
                    let string = env.new_string(reason.as_ref().unwrap())?;
                    assert_eq!(step(3, true), 5);
                    string.into()
                }
                4 => JObject::null(),
                _ => unreachable!(),
            };
            env.call_method(
                &activity.unwrap(),
                jni_str!("onNativeStatus"),
                jni_sig!("(Ljava/lang/String;)V"),
                &[JValue::Object(&failure)],
            )?;
            Ok(())
        });
    }))
}
