pub(crate) fn session_state() -> Result<crate::window::Session, String> {
    use objc2_core_foundation::{CFBoolean, CFString, CFType};
    let asleep = objc2_core_graphics::CGDisplayIsAsleep(objc2_core_graphics::CGMainDisplayID());
    let session = objc2_core_graphics::CGSessionCopyCurrentDictionary();
    let mut result = gm_present::gm_native_session(session.is_some(), asleep, 3).unwrap();
    if result == 9 {
        let session = session.as_ref().unwrap();
        let key = CFString::from_static_str("kCGSSessionOnConsoleKey");
        // SAFETY: the dictionary owns a nullable CF object for this key
        // and stays alive until the Boolean value has been copied.
        let value = unsafe { session.value((&*key as *const CFString).cast()) };
        let value = unsafe { value.cast::<CFType>().as_ref() };
        let observation = value
            .and_then(|v| v.downcast_ref::<CFBoolean>())
            .map_or(0, |b| 1 + u32::from(b.as_bool()));
        result = gm_present::gm_native_session(true, asleep, observation).unwrap();
    }
    if result == 8 {
        return Err("the session's kCGSessionOnConsoleKey is absent or not a boolean; fix: run in a logged-in graphical session".into());
    }
    Ok(crate::window::Session {
        present: result & 1 != 0,
        on_console: result & 2 != 0,
        asleep: result & 4 != 0,
    })
}
