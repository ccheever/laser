// Hostless VM operations. Session registration, broadcast and destruction
// use the real application. Each callback borrows its own thread environment.
#[cfg(test)]
mod window_vm {
    use super::*;
    use crate::jni_measure::{VmAttachOps, WakeOps};
    use std::sync::Mutex;

    struct Vm {
        mode: u8,
        events: Mutex<Vec<&'static str>>,
    }
    impl Vm {
        fn log(&self, event: &'static str) {
            self.events.lock().unwrap().push(event);
        }
    }
    struct Scope<'a>(&'a Vm);
    impl VmAttachOps for Scope<'_> {
        type Env = ();
        fn get_env(&mut self) -> Option<()> {
            self.0.log("query");
            (self.0.mode == 0).then_some(())
        }
        fn attach_current_thread(&mut self) -> Option<()> {
            self.0.log("attach");
            (self.0.mode == 1).then_some(())
        }
        fn detach_current_thread(&mut self) {
            self.0.log("detach");
        }
    }
    impl WakeOps for Scope<'_> {
        fn invoke_wake(&mut self) {
            self.0.log("invoke");
        }
        fn exception_pending(&mut self) -> bool {
            self.0.mode == 1
        }
        fn clear_exception(&mut self) {
            self.0.log("clear");
        }
    }
    // STOCK_GUARD
    struct Global(Arc<Vm>);
    impl Global {
        fn dispatch(&self, release: bool) {
            let mut scope = Scope(&self.0);
            let selector = std::env::var("AH_WINDOW_STOCK").unwrap_or_default();
            if selector.starts_with("ah_vm_") || selector == "ah_waker_use" {
                with_scoped_env(&mut scope, |s, _| {
                    if release {
                        s.0.log("delete");
                    } else {
                        guarded_wake(s);
                    }
                });
                return;
            }
            let mut op = k::ah_vm_query(true).unwrap();
            while matches!(op, 1 | 2) {
                let env = if op == 1 {
                    scope.get_env()
                } else {
                    scope.attach_current_thread()
                };
                op = k::ah_vm_complete(op, if env.is_some() { 0 } else { -1 }, env.is_some())
                    .unwrap();
            }
            match k::ah_waker_use(release, matches!(op, 3 | 4) as u32).unwrap() {
                11 => {
                    crate::jni_measure::guarded_wake(&mut scope);
                }
                12 => self.0.log("delete"),
                0 => {}
                _ => unreachable!(),
            }
            if k::ah_vm_release(op).unwrap() {
                scope.detach_current_thread();
            }
        }
    }
    impl Drop for Global {
        fn drop(&mut self) {
            self.dispatch(true);
        }
    }

    #[test]
    fn ah_window_vm() {
        let plan = contract::compile("component App\n  view\n    text \"wake\"\n")
            .unwrap()
            .encode();
        let app = AndroidApp::from_bytes(&plan).unwrap();
        let viewport = Viewport {
            width: 400.,
            height: 800.,
            font: 16.,
        };
        for (mode, expected) in [
            (0, &["query", "invoke", "query", "delete"][..]),
            (
                1,
                &[
                    "query", "attach", "invoke", "clear", "detach", "query", "attach", "delete",
                    "detach",
                ],
            ),
            (2, &["query", "attach", "query", "attach"]),
        ] {
            let vm = Arc::new(Vm {
                mode,
                events: Mutex::default(),
            });
            let global = Global(vm.clone());
            let session = Session::new_in_app(
                &app,
                2,
                false,
                false,
                "/",
                None,
                viewport,
                SafeAreaInsets::default(),
                crate::FixedMeasure,
                move || global.dispatch(false),
            )
            .unwrap();
            app.app.broadcast_fence(2, "/".into());
            assert!(vm.events.lock().unwrap().is_empty());
            app.app.broadcast_fence(1, "/".into());
            assert_eq!(Arc::strong_count(&vm), 2);
            drop(session);
            app.app.broadcast_fence(1, "/".into());
            assert_eq!(Arc::strong_count(&vm), 1);
            assert_eq!(*vm.events.lock().unwrap(), expected);
        }
    }
}
