pub(crate) fn report_to(env: &Env<'_>, activity: JObject<'_>) -> Result<LaunchStatus> {
    let mut vm = None;
    let mut target = None;
    let mut object = Some(activity);
    let mut failure = None;
    for step in 0.. {
        match ash::ash_target(step, failure.is_none()).unwrap() {
            0 => return Err(failure.unwrap()),
            1 => match env.get_java_vm() {
                Ok(v) => vm = Some(v),
                Err(e) => failure = Some(e),
            },
            2 => match env.new_weak_ref(object.take().unwrap()) {
                Ok(v) => target = Some(v),
                Err(e) => failure = Some(e),
            },
            3 => break,
            _ => unreachable!(),
        }
    }
    let (vm, target) = (vm.unwrap(), target.unwrap());
    Ok(Arc::new(move |result| {
        let reason = result.err();
        let step = |i, ok| ash::ash_status(i, ok, reason.is_some()).unwrap();
        if step(0, true) != 1 {
            return;
        }
        let _ = vm.attach_current_thread_for_scope(|env| -> Result<()> {
            if step(1, true) != 2 {
                return Ok(());
            }
            let activity = target.upgrade_local(env);
            let failure = match step(2, matches!(activity, Ok(Some(_)))) {
                0 => return activity.map(|_| ()),
                3 => {
                    let string = env.new_string(reason.as_ref().unwrap());
                    if step(3, string.is_ok()) != 5 {
                        return string.map(|_| ());
                    }
                    string?.into()
                }
                4 => JObject::null(),
                _ => unreachable!(),
            };
            env.call_method(
                &activity?.unwrap(),
                jni_str!("onNativeStatus"),
                jni_sig!("(Ljava/lang/String;)V"),
                &[JValue::Object(&failure)],
            )?;
            Ok(())
        });
    }))
}
