//! Gate 3.0a (`LLP 0016 §1.1`): Narrow synchronous C ABI staticlib/cdylib embedding live `ibex3`.
//!
//! This crate is the ONLY handwritten Rust `unsafe` FFI shim for Laser Target B (honestly
//! accounted in `laser audit`). Every `extern "C"` entrypoint is guarded by `catch_unwind`
//! under `panic = "unwind"` so panics never unwind across FFI.
//!
//! @ref LLP 0016#11-decision-1--host-entry-point--synchronous-ibex-embed-c-c-abi — ibex-embed-c implementation

#[cfg(feature = "compiler")]
use ibex_compile::{CompileOptions, compile_source};
use ibex_value::Value;
use ibex_vm::abi::{DISPATCH_BUDGET, DISPATCH_OOM, IbexAotFn};
use ibex_vm::{HostClock, HostCryptoRng, HostEnv, HostRng, HostRoot, RealmTemplate, Vm, VmConfig};
use std::ffi::c_void;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread::ThreadId;

pub const IBEX_CALL_OK: i32 = 0;
pub const IBEX_CALL_OOF: i32 = 1;
pub const IBEX_CALL_OOM: i32 = 2;
pub const IBEX_CALL_THROW: i32 = 3;
pub const IBEX_CALL_PANIC: i32 = 4;
pub const IBEX_CALL_ERR_THREAD: i32 = 5;
pub const IBEX_CALL_ERR_ARG: i32 = 6;

pub const IBEX_VAL_UNDEF: u32 = 0;
pub const IBEX_VAL_BOOL: u32 = 1;
pub const IBEX_VAL_I32: u32 = 2;
pub const IBEX_VAL_F64: u32 = 3;
pub const IBEX_VAL_BYTES_RO: u32 = 4;

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct IbexVal {
    pub tag: u32,
    pub len: u32,
    pub i_or_bits: i64,
    pub bytes_ptr: *const u8,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Default)]
pub struct IbexCallStats {
    pub fuel_spent: u64,
    pub gc_count: u64,
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct IbexEmbedAotTable {
    pub ibc_hash: u64,
    pub abi_version: u32,
    pub num_fns: u32,
    pub fns_ptr: *const c_void,
}

pub type IbexClockFn = Option<unsafe extern "C" fn(*mut c_void) -> i64>;

/// Strictly immutable, `Sync` realm template shared read-only across worker threads.
pub struct IbexEmbedTemplate {
    tmpl: RealmTemplate,
}

// Compile-time guarantee that `IbexEmbedTemplate` is `Send + Sync` (Opus Pass 2 #1).
const _: fn() = || {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<IbexEmbedTemplate>();
};

/// Per-VM SplitMix64 RNG state (strictly isolated per VM, zero shared mutable state).
struct SplitMix64State {
    state: AtomicU64,
}

impl SplitMix64State {
    fn new(seed: u64) -> Arc<Self> {
        Arc::new(Self {
            state: AtomicU64::new(if seed == 0 { 0x9e37_79b9_7f4a_7c15 } else { seed }),
        })
    }

    fn next(&self) -> u64 {
        let mut z = self
            .state
            .fetch_add(0x9e37_79b9_7f4a_7c15, Ordering::Relaxed)
            .wrapping_add(0x9e37_79b9_7f4a_7c15);
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
}

/// Thread-affine worker VM shell paired with its GC-rooted resolved global callable slots.
pub struct IbexEmbedVm {
    owner_thread: ThreadId,
    vm: Vm,
    /// Resolved `(global_name, GC-traced HostRoot)` slots so `collect_major()` / nursery GC
    /// updates every cached callable pointer automatically!
    fn_slots: Vec<(String, HostRoot)>,
    rng_state: Option<Arc<SplitMix64State>>,
}

fn make_host_env(
    det_seed: u64,
    clock_fn_opt: IbexClockFn,
    clock_ctx: *mut c_void,
) -> (HostEnv, Option<Arc<SplitMix64State>>) {
    let mut env = if det_seed != 0 || clock_fn_opt.is_some() {
        HostEnv::sandboxed(0)
    } else {
        HostEnv::default()
    };
    if let Some(cb) = clock_fn_opt {
        let ctx_addr = clock_ctx as usize;
        env.clock = HostClock::Callback(Arc::new(move || unsafe { cb(ctx_addr as *mut c_void) }));
    }
    let rng_arc = if det_seed != 0 {
        let st = SplitMix64State::new(det_seed);
        let st_math = Arc::clone(&st);
        env.rng = Some(HostRng::from_next_u64(move || st_math.next()));
        let st_crypto = Arc::clone(&st);
        env.crypto_rng = HostCryptoRng::Custom(HostRng::from_next_u64(move || st_crypto.next()));
        Some(st)
    } else {
        None
    };
    (env, rng_arc)
}

#[inline]
fn vm_gc_count(vm: &Vm) -> u64 {
    vm.heap.minor_gcs.saturating_add(vm.heap.major_gcs)
}

#[cfg(feature = "compiler")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ibex_embed_compile_ts(
    src_ptr: *const u8,
    src_len: usize,
    out_ibc_ptr: *mut *mut u8,
    out_ibc_len: *mut usize,
) -> i32 {
    let res = catch_unwind(AssertUnwindSafe(|| {
        if src_ptr.is_null() || out_ibc_ptr.is_null() || out_ibc_len.is_null() {
            return IBEX_CALL_ERR_ARG;
        }
        let src_bytes = unsafe { std::slice::from_raw_parts(src_ptr, src_len) };
        let Ok(src_str) = std::str::from_utf8(src_bytes) else {
            return IBEX_CALL_ERR_ARG;
        };
        let Ok(ibc) = compile_source(
            src_str,
            &CompileOptions {
                is_typescript: true,
                is_script: true,
                ..CompileOptions::default()
            },
        ) else {
            return IBEX_CALL_ERR_ARG;
        };
        let boxed = ibc.into_boxed_slice();
        let len = boxed.len();
        let ptr = Box::into_raw(boxed) as *mut u8;
        unsafe {
            *out_ibc_ptr = ptr;
            *out_ibc_len = len;
        }
        IBEX_CALL_OK
    }));
    res.unwrap_or(IBEX_CALL_PANIC)
}

#[cfg(not(feature = "compiler"))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ibex_embed_compile_ts(
    _src_ptr: *const u8,
    _src_len: usize,
    _out_ibc_ptr: *mut *mut u8,
    _out_ibc_len: *mut usize,
) -> i32 {
    IBEX_CALL_ERR_ARG
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ibex_embed_bytes_free(ptr: *mut u8, len: usize) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if !ptr.is_null() {
            let slice_ptr = core::ptr::slice_from_raw_parts_mut(ptr, len);
            unsafe { drop(Box::from_raw(slice_ptr)) };
        }
    }));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ibex_embed_template_new(
    ibc_ptr: *const u8,
    ibc_len: usize,
    aot_opt: *const IbexEmbedAotTable,
    out_tmpl: *mut *mut IbexEmbedTemplate,
) -> i32 {
    let res = catch_unwind(AssertUnwindSafe(|| {
        if ibc_ptr.is_null() || ibc_len == 0 || out_tmpl.is_null() {
            return IBEX_CALL_ERR_ARG;
        }
        let ibc = unsafe { std::slice::from_raw_parts(ibc_ptr, ibc_len) }.to_vec();
        let mut vm = match Vm::new(VmConfig {
            max_heap_bytes: 4 * 1024 * 1024,
            fuel_budget: 10_000_000,
            host_env: HostEnv::sandboxed(0),
            ..VmConfig::default()
        }) {
            Ok(v) => v,
            Err(_) => return IBEX_CALL_OOM,
        };
        if vm.load_module(ibc).is_err() {
            return IBEX_CALL_ERR_ARG;
        }
        if !aot_opt.is_null() {
            let aot = unsafe { &*aot_opt };
            if aot.fns_ptr.is_null() && aot.num_fns > 0 {
                return IBEX_CALL_ERR_ARG;
            }
            let slice = if aot.num_fns == 0 {
                &[]
            } else {
                unsafe {
                    core::slice::from_raw_parts(
                        aot.fns_ptr as *const Option<IbexAotFn>,
                        aot.num_fns as usize,
                    )
                }
            };
            if vm
                .register_aot_functions(aot.ibc_hash, aot.abi_version, slice)
                .is_err()
            {
                return IBEX_CALL_ERR_ARG;
            }
        }
        if vm.run_loaded_module_stepped().is_err() {
            return IBEX_CALL_THROW;
        }
        let tmpl = match vm.capture_realm_template() {
            Ok(t) => t,
            Err(_) => return IBEX_CALL_ERR_ARG,
        };
        let boxed = Box::new(IbexEmbedTemplate { tmpl });
        unsafe { *out_tmpl = Box::into_raw(boxed) };
        IBEX_CALL_OK
    }));
    res.unwrap_or(IBEX_CALL_PANIC)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ibex_embed_vm_new(
    tmpl: *const IbexEmbedTemplate,
    max_heap_bytes: u32,
    fuel_budget: u64,
    det_seed: u64,
    clock_fn_opt: IbexClockFn,
    clock_ctx: *mut c_void,
    out_vm: *mut *mut IbexEmbedVm,
) -> i32 {
    let res = catch_unwind(AssertUnwindSafe(|| {
        if tmpl.is_null() || out_vm.is_null() {
            return IBEX_CALL_ERR_ARG;
        }
        let tmpl_ref = unsafe { &*tmpl };
        let (host_env, rng_state) = make_host_env(det_seed, clock_fn_opt, clock_ctx);
        let heap_cap = (max_heap_bytes as usize).max(tmpl_ref.tmpl.min_heap_bytes());
        let mut vm = match Vm::new(VmConfig {
            max_heap_bytes: heap_cap,
            fuel_budget,
            host_env,
            ..VmConfig::default()
        }) {
            Ok(v) => v,
            Err(_) => return IBEX_CALL_OOM,
        };
        if vm.reset_from_template(&tmpl_ref.tmpl).is_err() {
            return IBEX_CALL_OOM;
        }
        if det_seed != 0 {
            vm.rng_state = det_seed;
        }
        vm.set_deadline(None);
        let boxed = Box::new(IbexEmbedVm {
            owner_thread: std::thread::current().id(),
            vm,
            fn_slots: Vec::new(),
            rng_state,
        });
        unsafe { *out_vm = Box::into_raw(boxed) };
        IBEX_CALL_OK
    }));
    res.unwrap_or(IBEX_CALL_PANIC)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ibex_embed_vm_resolve_global(
    vm_ptr: *mut IbexEmbedVm,
    name_ptr: *const u8,
    name_len: usize,
    out_fn_slot: *mut u32,
) -> i32 {
    let res = catch_unwind(AssertUnwindSafe(|| {
        if vm_ptr.is_null() || name_ptr.is_null() || out_fn_slot.is_null() {
            return IBEX_CALL_ERR_ARG;
        }
        let handle = unsafe { &mut *vm_ptr };
        if handle.owner_thread != std::thread::current().id() {
            return IBEX_CALL_ERR_THREAD;
        }
        let bytes = unsafe { std::slice::from_raw_parts(name_ptr, name_len) };
        let Ok(name) = std::str::from_utf8(bytes) else {
            return IBEX_CALL_ERR_ARG;
        };
        let val = handle.vm.get_global(name);
        if !val.is_object() {
            return IBEX_CALL_ERR_ARG;
        }
        let root = handle.vm.pin_host_root(val, 0);
        let slot = handle.fn_slots.len() as u32;
        handle.fn_slots.push((name.to_owned(), root));
        unsafe { *out_fn_slot = slot };
        IBEX_CALL_OK
    }));
    res.unwrap_or(IBEX_CALL_PANIC)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ibex_embed_vm_call(
    vm_ptr: *mut IbexEmbedVm,
    fn_slot: u32,
    args_ptr: *const IbexVal,
    argc: u32,
    fuel_budget: u64,
    out_ret: *mut IbexVal,
    out_stats: *mut IbexCallStats,
) -> i32 {
    let res = catch_unwind(AssertUnwindSafe(|| {
        if vm_ptr.is_null() || (argc > 0 && args_ptr.is_null()) || argc > 16 {
            return IBEX_CALL_ERR_ARG;
        }
        let handle = unsafe { &mut *vm_ptr };
        if handle.owner_thread != std::thread::current().id() {
            return IBEX_CALL_ERR_THREAD;
        }
        let Some((_, root)) = handle.fn_slots.get(fn_slot as usize) else {
            return IBEX_CALL_ERR_ARG;
        };
        let Some(callee) = handle.vm.read_host_root(root) else {
            return IBEX_CALL_ERR_ARG;
        };

        let fuel_before = handle.vm.fuel_spent();
        handle.vm.set_fuel_budget(fuel_budget);

        // Copy-in tagged args (zero retained caller pointers past this call!).
        let mut js_args = [Value::UNDEFINED; 16];
        let n = argc as usize;
        if n > 0 {
            let raw_args = unsafe { std::slice::from_raw_parts(args_ptr, n) };
            for (i, av) in raw_args.iter().enumerate() {
                js_args[i] = match av.tag {
                    IBEX_VAL_UNDEF => Value::UNDEFINED,
                    IBEX_VAL_BOOL => {
                        if av.i_or_bits != 0 {
                            Value::TRUE
                        } else {
                            Value::FALSE
                        }
                    }
                    IBEX_VAL_I32 => Value::from_i32(av.i_or_bits as i32),
                    IBEX_VAL_F64 => Value::from_f64(f64::from_bits(av.i_or_bits as u64)),
                    IBEX_VAL_BYTES_RO => {
                        if av.len > 0 && av.bytes_ptr.is_null() {
                            return IBEX_CALL_ERR_ARG;
                        }
                        let b = if av.len == 0 {
                            &[]
                        } else {
                            unsafe { std::slice::from_raw_parts(av.bytes_ptr, av.len as usize) }
                        };
                        let Ok(s) = std::str::from_utf8(b) else {
                            return IBEX_CALL_ERR_ARG;
                        };
                        match handle.vm.alloc_str(s) {
                            Ok(ptr) => Value::from_string(ptr),
                            Err(_) => {
                                if !out_stats.is_null() {
                                    unsafe {
                                        *out_stats = IbexCallStats {
                                            fuel_spent: handle.vm.fuel_spent().saturating_sub(fuel_before),
                                            gc_count: vm_gc_count(&handle.vm),
                                        };
                                    }
                                }
                                return IBEX_CALL_OOM;
                            }
                        }
                    }
                    _ => return IBEX_CALL_ERR_ARG,
                };
            }
        }

        let call_res = handle
            .vm
            .call_value(callee, Value::UNDEFINED, &js_args[..n]);
        let stats = IbexCallStats {
            fuel_spent: handle.vm.fuel_spent().saturating_sub(fuel_before),
            gc_count: vm_gc_count(&handle.vm),
        };
        if !out_stats.is_null() {
            unsafe { *out_stats = stats };
        }

        match call_res {
            Ok(v) => {
                if !out_ret.is_null() {
                    let encoded = if let Some(d) = v.as_f64() {
                        let as_i = d as i32;
                        if (as_i as f64) == d && !(d == 0.0 && d.is_sign_negative()) {
                            IbexVal {
                                tag: IBEX_VAL_I32,
                                len: 0,
                                i_or_bits: as_i as i64,
                                bytes_ptr: core::ptr::null(),
                            }
                        } else {
                            IbexVal {
                                tag: IBEX_VAL_F64,
                                len: 0,
                                i_or_bits: d.to_bits() as i64,
                                bytes_ptr: core::ptr::null(),
                            }
                        }
                    } else if let Some(b) = v.as_bool() {
                        IbexVal {
                            tag: IBEX_VAL_BOOL,
                            len: 0,
                            i_or_bits: i64::from(b),
                            bytes_ptr: core::ptr::null(),
                        }
                    } else {
                        IbexVal {
                            tag: IBEX_VAL_UNDEF,
                            len: 0,
                            i_or_bits: 0,
                            bytes_ptr: core::ptr::null(),
                        }
                    };
                    unsafe { *out_ret = encoded };
                }
                IBEX_CALL_OK
            }
            Err(_) => {
                if handle.vm.budget_exhausted() || handle.vm.state.status == DISPATCH_BUDGET {
                    IBEX_CALL_OOF
                } else if handle.vm.memory_exhausted() || handle.vm.state.status == DISPATCH_OOM {
                    IBEX_CALL_OOM
                } else {
                    IBEX_CALL_THROW
                }
            }
        }
    }));
    res.unwrap_or(IBEX_CALL_PANIC)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ibex_embed_vm_reset(
    vm_ptr: *mut IbexEmbedVm,
    tmpl: *const IbexEmbedTemplate,
    fuel_budget: u64,
    det_seed: u64,
) -> i32 {
    let res = catch_unwind(AssertUnwindSafe(|| {
        if vm_ptr.is_null() || tmpl.is_null() {
            return IBEX_CALL_ERR_ARG;
        }
        let handle = unsafe { &mut *vm_ptr };
        if handle.owner_thread != std::thread::current().id() {
            return IBEX_CALL_ERR_THREAD;
        }
        let tmpl_ref = unsafe { &*tmpl };
        // Unpin existing HostRoots before reset, reset from template, then re-pin every slot!
        handle.vm.unpin_turn_roots(0);
        if handle.vm.reset_from_template(&tmpl_ref.tmpl).is_err() {
            return IBEX_CALL_OOM;
        }
        handle.vm.set_fuel_budget(fuel_budget);
        handle.vm.set_deadline(None);
        if det_seed != 0 {
            handle.vm.rng_state = det_seed;
            if let Some(ref st) = handle.rng_state {
                st.state.store(det_seed, Ordering::Relaxed);
            }
        }
        // Re-resolve & GC-root cached global callable values after heap reset!
        for (name, root) in &mut handle.fn_slots {
            let v = handle.vm.get_global(name);
            *root = handle.vm.pin_host_root(v, 0);
        }
        IBEX_CALL_OK
    }));
    res.unwrap_or(IBEX_CALL_PANIC)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ibex_embed_vm_force_gc(
    vm_ptr: *mut IbexEmbedVm,
    out_gc_count: *mut u64,
) -> i32 {
    let res = catch_unwind(AssertUnwindSafe(|| {
        if vm_ptr.is_null() {
            return IBEX_CALL_ERR_ARG;
        }
        let handle = unsafe { &mut *vm_ptr };
        if handle.owner_thread != std::thread::current().id() {
            return IBEX_CALL_ERR_THREAD;
        }
        if handle.vm.collect_major().is_err() {
            return IBEX_CALL_OOM;
        }
        if !out_gc_count.is_null() {
            unsafe { *out_gc_count = vm_gc_count(&handle.vm) };
        }
        IBEX_CALL_OK
    }));
    res.unwrap_or(IBEX_CALL_PANIC)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ibex_embed_vm_free(vm_ptr: *mut IbexEmbedVm) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if !vm_ptr.is_null() {
            unsafe { drop(Box::from_raw(vm_ptr)) };
        }
    }));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ibex_embed_template_free(tmpl_ptr: *mut IbexEmbedTemplate) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if !tmpl_ptr.is_null() {
            unsafe { drop(Box::from_raw(tmpl_ptr)) };
        }
    }));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ibex_embed_test_trigger_panic(vm_ptr: *mut IbexEmbedVm) -> i32 {
    let res = catch_unwind(AssertUnwindSafe(|| {
        if vm_ptr.is_null() {
            return IBEX_CALL_ERR_ARG;
        }
        panic!("intentional Gate 3.0a catch_unwind boundary test");
    }));
    res.unwrap_or(IBEX_CALL_PANIC)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(feature = "compiler")]
    fn shared_template_8_threads_and_panic_recovery_tsan_clean() {
        let src = b"
function evalPolicy(tenantId: number, eventCode: number, amount: number): number {
  let allow = false;
  let fee = 0;
  if (tenantId === 0) {
    allow = amount >= 0 && amount <= 100000;
    if (allow) { fee = Math.floor((amount * 2) / 100) + 10; }
  } else if (tenantId === 1) {
    allow = eventCode !== 0 && amount <= 50000;
    if (allow) { fee = Math.floor((amount * 3) / 100); }
  } else if (tenantId === 2) {
    allow = amount > 0;
    if (allow) { fee = 25; }
  } else if (tenantId === 3) {
    allow = amount <= 10000;
    if (allow) { fee = 5; }
  }
  if (!allow) { return 0; }
  return (fee << 1) | 1;
}
function throwBoom(): number { throw new Error('boom'); }
";
        let mut ibc_ptr = core::ptr::null_mut();
        let mut ibc_len = 0usize;
        assert_eq!(
            unsafe { ibex_embed_compile_ts(src.as_ptr(), src.len(), &mut ibc_ptr, &mut ibc_len) },
            IBEX_CALL_OK
        );
        let mut tmpl_ptr = core::ptr::null_mut();
        assert_eq!(
            unsafe { ibex_embed_template_new(ibc_ptr, ibc_len, core::ptr::null(), &mut tmpl_ptr) },
            IBEX_CALL_OK
        );
        unsafe { ibex_embed_bytes_free(ibc_ptr, ibc_len) };

        let tmpl_addr = tmpl_ptr as usize;
        let mut handles = Vec::new();
        for tid in 0..8usize {
            handles.push(std::thread::spawn(move || {
                let tmpl = tmpl_addr as *const IbexEmbedTemplate;
                let mut vm = core::ptr::null_mut();
                assert_eq!(
                    unsafe {
                        ibex_embed_vm_new(
                            tmpl,
                            2 * 1024 * 1024,
                            100_000,
                            0x1000 + tid as u64,
                            None,
                            core::ptr::null_mut(),
                            &mut vm,
                        )
                    },
                    IBEX_CALL_OK
                );
                let mut s_pol = 0u32;
                let mut s_thr = 0u32;
                assert_eq!(
                    unsafe { ibex_embed_vm_resolve_global(vm, b"evalPolicy".as_ptr(), 10, &mut s_pol) },
                    IBEX_CALL_OK
                );
                assert_eq!(
                    unsafe { ibex_embed_vm_resolve_global(vm, b"throwBoom".as_ptr(), 9, &mut s_thr) },
                    IBEX_CALL_OK
                );
                let args = [
                    IbexVal { tag: IBEX_VAL_I32, len: 0, i_or_bits: 0, bytes_ptr: core::ptr::null() },
                    IbexVal { tag: IBEX_VAL_I32, len: 0, i_or_bits: 1, bytes_ptr: core::ptr::null() },
                    IbexVal { tag: IBEX_VAL_I32, len: 0, i_or_bits: 12_500, bytes_ptr: core::ptr::null() },
                ];
                let mut out = IbexVal { tag: 0, len: 0, i_or_bits: 0, bytes_ptr: core::ptr::null() };
                let mut stats = IbexCallStats::default();
                for i in 0..100 {
                    assert_eq!(
                        unsafe { ibex_embed_vm_call(vm, s_pol, args.as_ptr(), 3, 100_000, &mut out, &mut stats) },
                        IBEX_CALL_OK
                    );
                    assert_eq!(out.i_or_bits, 521);
                    if i == 50 {
                        assert_eq!(
                            unsafe { ibex_embed_vm_call(vm, s_thr, core::ptr::null(), 0, 100_000, core::ptr::null_mut(), core::ptr::null_mut()) },
                            IBEX_CALL_THROW
                        );
                        assert_eq!(
                            unsafe { ibex_embed_vm_reset(vm, tmpl, 100_000, 0x2000 + tid as u64) },
                            IBEX_CALL_OK
                        );
                    }
                }
                assert_eq!(unsafe { ibex_embed_test_trigger_panic(vm) }, IBEX_CALL_PANIC);
                unsafe { ibex_embed_vm_free(vm) };
            }));
        }
        for h in handles {
            h.join().expect("worker thread ok");
        }
        unsafe { ibex_embed_template_free(tmpl_ptr) };
    }
}
