#[cfg(test)]
mod trace {
    use super::*;
    #[derive(Default)]
    struct Loan {
        ops: Vec<u8>,
        stage: u8,
        fail: u8,
        null: bool,
    }
    impl Loan {
        fn pending(&mut self) -> bool {
            self.ops.push(2);
            self.stage == self.fail
        }
        fn clear(&mut self) {
            self.ops.push(5);
        }
        fn finish(&self, kind: u32, size: f32, result: Metrics) {
            let mut x = vec![self.fail, self.null as u8];
            x.extend(size.to_le_bytes());
            let mut answer = self.ops.clone();
            for f in [result.width, result.height, result.baseline] {
                answer.extend(f.to_le_bytes());
            }
            crate::ah_trace::emit(kind, &x, &answer);
        }
    }
    impl MeasureOps for Loan {
        type JString = ();
        fn new_string(&mut self, _: &str) -> Option<()> {
            self.ops.push(1);
            self.stage = 1;
            (!self.null).then_some(())
        }
        fn invoke_measure(
            &mut self,
            _: &(),
            _: f32,
            _: u16,
            _: u16,
            _: bool,
            _: f32,
            _: bool,
            _: f32,
        ) {
            self.ops.push(3);
            self.stage = 2;
        }
        fn delete_local_ref(&mut self, _: ()) {
            self.ops.push(4)
        }
        fn exception_pending(&mut self) -> bool {
            self.pending()
        }
        fn clear_exception(&mut self) {
            self.clear()
        }
        fn read_out_array(&mut self, out: &mut [f32; 3]) {
            self.ops.push(6);
            self.stage = 3;
            *out = [100., 20., 16.];
        }
    }
    impl WakeOps for Loan {
        fn invoke_wake(&mut self) {
            self.ops.push(7);
            self.stage = 1;
        }
        fn exception_pending(&mut self) -> bool {
            self.pending()
        }
        fn clear_exception(&mut self) {
            self.clear()
        }
    }
    impl VmAttachOps for Loan {
        type Env = u32;
        fn get_env(&mut self) -> Option<u32> {
            self.ops.push(8);
            (!self.null).then_some(1)
        }
        fn attach_current_thread(&mut self) -> Option<u32> {
            self.ops.push(9);
            (self.fail == 0).then_some(2)
        }
        fn detach_current_thread(&mut self) {
            self.ops.push(11)
        }
    }
    #[test]
    fn trace_guards() {
        for null in [true, false] {
            for fail in 0..4 {
                let loan = || Loan {
                    null,
                    fail,
                    ..Loan::default()
                };
                for size in [0., 12., 16., -0., f32::MAX] {
                    let mut m = loan();
                    let got =
                        guarded_measure(&mut m, "hello", size, 400, 0, false, 0., false, 300.);
                    m.finish(1, size, got);
                }
                let mut w = loan();
                let ok = guarded_wake(&mut w);
                w.ops.push(ok as u8);
                crate::ah_trace::emit(2, &[fail], &w.ops);
                let mut vm = loan();
                let env = with_scoped_env(&mut vm, |v, e| {
                    v.ops.push(10);
                    e
                });
                vm.ops.push(env.unwrap_or(0) as u8);
                crate::ah_trace::emit(3, &[fail, null as u8], &vm.ops);
            }
        }
    }
}
