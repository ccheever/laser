    let port=port::Port::new();
    let request=|phase|port::native::ffi::cp_session_setup_step(
        SELECT,links.styles.is_some_and(|s|s.borders.is_some()),
        links.styles.is_some_and(|s|s.insets.is_some()),initial_env.is_some(),
        links.styles.is_some_and(|s|s.font_math.is_some()),phase,
    ).unwrap();
    let mut setup=request(0);
    let borders=if setup==1 {
        setup=request(1);
        links.styles.unwrap().borders
    }else{None};
