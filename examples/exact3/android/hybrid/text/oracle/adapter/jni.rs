use crate::ah_k as k;
fn step(state: u32, result: bool) -> u32 {
    k::ah_jni_step(state, result).unwrap()
}
fn metrics(bits: [u32; 3]) -> Metrics {
    let [width, height, baseline] = bits.map(f32::from_bits);
    Metrics {
        width,
        height,
        baseline,
    }
}
pub(crate) fn fallback_metrics(size: f32) -> Metrics {
    let mut out = [0; 3];
    assert!(k::ah_jni_fallback(size.to_bits(), &mut out).unwrap());
    metrics(out)
}
pub(crate) fn guarded_measure<O: MeasureOps>(
    ops: &mut O,
    text: &str,
    size: f32,
    weight: u16,
    family: u16,
    italic: bool,
    line: f32,
    tabular: bool,
    width: f32,
) -> Metrics {
    let mut string = None;
    let mut out = [0.; 3];
    let mut op = 1;
    loop {
        let answer = match op {
            1 => {
                string = ops.new_string(text);
                string.is_some()
            }
            2 | 3 | 5 | 8 => ops.exception_pending(),
            4 => {
                ops.invoke_measure(
                    string.as_ref().unwrap(),
                    size,
                    weight,
                    family,
                    italic,
                    line,
                    tabular,
                    width,
                );
                false
            }
            6 | 11 => {
                ops.delete_local_ref(string.take().unwrap());
                false
            }
            7 => {
                ops.read_out_array(&mut out);
                false
            }
            9 | 10 => {
                ops.clear_exception();
                false
            }
            20 => return fallback_metrics(size),
            21 => return metrics(out.map(f32::to_bits)),
            _ => unreachable!(),
        };
        op = step(op, answer);
    }
}
pub(crate) fn guarded_wake<O: WakeOps>(ops: &mut O) -> bool {
    let mut op = 12;
    loop {
        let answer = match op {
            12 => {
                ops.invoke_wake();
                false
            }
            13 => ops.exception_pending(),
            14 => {
                ops.clear_exception();
                false
            }
            22 => return true,
            23 => return false,
            _ => unreachable!(),
        };
        op = step(op, answer);
    }
}
pub(crate) fn with_scoped_env<V: VmAttachOps, R>(
    vm: &mut V,
    f: impl FnOnce(&mut V, V::Env) -> R,
) -> Option<R> {
    let mut op = 15;
    let mut env = None;
    let mut out = None;
    let mut callback = Some(f);
    loop {
        let answer = match op {
            15 => {
                env = vm.get_env();
                env.is_some()
            }
            16 => {
                env = vm.attach_current_thread();
                env.is_some()
            }
            17 | 18 => {
                out = Some(callback.take().unwrap()(vm, env.unwrap()));
                false
            }
            19 => {
                vm.detach_current_thread();
                false
            }
            22 | 23 => return out,
            _ => unreachable!(),
        };
        op = step(op, answer);
    }
}
