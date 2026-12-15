#[doc(hidden)]
pub fn registration(done: u32, success: bool) -> i32 {
    ash::ash_register(done, success).unwrap()
}

#[macro_export]
macro_rules! register_surface_activity {
    ($vm:expr, $methods:expr) => {
        $crate::register_surface_activity!($vm, $methods, ::jni::jni_str!("ASH_CLASS"))
    };
    ($vm:expr, $methods:expr, $class:expr) => {{
        use $crate::boundary::registration as step;
        let mut completed = 0;
        assert_eq!(step(completed, true), 1);
        let result = $vm.attach_current_thread_for_scope(|env| -> ::jni::errors::Result<()> {
            completed = 1;
            assert_eq!(step(completed, true), 2);
            let class = env.find_class($class)?;
            completed = 2;
            assert_eq!(step(completed, true), 3);
            env.register_native_methods(&class, $methods)?;
            completed = 3;
            Ok(())
        });
        step(completed, result.is_ok())
    }};
}
