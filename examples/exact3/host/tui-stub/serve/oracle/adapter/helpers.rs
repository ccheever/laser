use crate::tui_abi::ffi;

fn literal(id: u32) -> String {
    let mut dst = [0; 64];
    let n = ffi::tui_helper_literal(id, &mut dst).unwrap() as usize;
    std::str::from_utf8(&dst[..n]).unwrap().into()
}
fn next(s: &mut [u64; 4], kind: u32, ok: bool, value: usize) -> u32 {
    let op = ffi::tui_helper_next(s, kind, ok, value as u64).unwrap();
    s[0] = op as u64;
    op
}
pub(super) fn make_err(vm: &mut Vm, msg: &str) -> JsValue {
    let proto = vm.roots.intrinsics.error_proto;
    make_error_with_proto(vm, proto, &literal(100), msg)
}

pub(super) fn alloc_str(vm: &mut Vm, s: &str) -> Result<JsValue, JsValue> {
    let mut state = [0; 4];
    let mut res = None;
    loop {
        match next(&mut state, 10, res.is_some(), 0) {
            10 => res = vm.alloc_str(s).ok().map(JsValue::from_string),
            1 => return Ok(res.unwrap()),
            code @ 101 => return Err(make_err(vm, &literal(code))),
            _ => unreachable!(),
        }
    }
}

pub(super) fn set_prop(
    vm: &mut Vm,
    obj_root: usize,
    key: &str,
    val: JsValue,
) -> Result<(), JsValue> {
    let mut state = [0; 4];
    let (mut arg, mut ok, mut err) = (0, true, None);
    loop {
        match next(&mut state, 11, ok, arg) {
            11 => arg = vm.push_root(val),
            12 => {
                let atom = vm.roots.atoms.intern(key);
                let ptr = vm.root_at(obj_root).as_ptr().unwrap();
                let v = vm.root_at(state[3] as usize);
                ok = put_own_prop_unchecked(vm, ptr, atom, v).is_ok();
            }
            102 => err = Some(make_err(vm, &literal(102))),
            13 => vm.pop_roots(state[3] as usize),
            1 => return Ok(()),
            3 => return Err(err.unwrap()),
            _ => unreachable!(),
        }
    }
}

pub(super) fn construct_via_reflect(
    vm: &mut Vm,
    ctor: JsValue,
    args: &[JsValue],
) -> Result<JsValue, JsValue> {
    let mut state = [0; 4];
    let (mut arg, mut ok) = (args.len(), true);
    let mut arr = 0;
    let mut result = Ok(JsValue::UNDEFINED);
    loop {
        let op = next(&mut state, 20, ok, arg);
        let root = state[3] as usize;
        let i = state[2] as usize;
        match op {
            20 => arg = vm.push_root(ctor),
            21 => {
                vm.push_root(args[i]);
            }
            22 => match alloc_array(vm, state[1] as usize, ibex_heap::ElementsKind::PackedValues) {
                Ok(ptr) => arr = vm.push_root(JsValue::from_object(ptr)),
                Err(_) => ok = false,
            },
            23 => {
                let v = vm.root_at(root + 1 + i);
                let ptr = vm.root_at(arr).as_ptr().unwrap();
                ok = array_push(vm, ptr, v).is_ok();
            }
            24 => {
                let reflect = vm.get_global(&literal(107));
                let atom = vm.roots.atoms.intern(&literal(108));
                let f = get_prop_by_atom(vm, reflect, atom);
                let r = vm.push_root(reflect);
                let fun = vm.push_root(f);
                result = vm.call_value(
                    vm.root_at(fun),
                    vm.root_at(r),
                    &[vm.root_at(root), vm.root_at(arr)],
                );
                ok = result.is_ok();
            }
            13 => vm.pop_roots(root),
            1 | 3 => return result,
            code @ (103 | 104) => return Err(make_err(vm, &literal(code))),
            _ => unreachable!(),
        }
    }
}

pub(super) fn alloc_u8_array(vm: &mut Vm, bytes: Vec<u8>) -> Result<JsValue, JsValue> {
    let mut state = [0; 4];
    let n = bytes.len();
    let mut bytes = Some(bytes);
    let mut ptr = None;
    loop {
        match next(&mut state, 30, ptr.is_some(), n) {
            30 => {
                ptr = alloc_array_buffer_from_box(vm, bytes.take().unwrap().into_boxed_slice()).ok()
            }
            31 => ptr = alloc_typed_array_view(vm, TypedArrayKind::Uint8, ptr.unwrap(), 0, n).ok(),
            1 => return Ok(JsValue::from_object(ptr.unwrap())),
            code @ (105 | 106) => return Err(make_err(vm, &literal(code))),
            _ => unreachable!(),
        }
    }
}

pub(super) fn read_bytes_val(vm: &Vm, val: JsValue) -> Option<Vec<u8>> {
    let mut span = [0; 2];
    let (kind, detached, handle, start, len) = unsafe {
        let p = val.as_ptr().map(|p| vm.heap.ptr_to_raw(p));
        match p.and_then(|p| (*(p as *const CellHeader)).kind()) {
            Some(CellKind::TypedArray) => {
                let a = &*(p.unwrap() as *const TypedArrayCell);
                (
                    1,
                    is_typed_array_detached(vm, a),
                    Some(a.ept_handle),
                    a.byte_offset,
                    a.byte_len,
                )
            }
            Some(CellKind::ArrayBuffer) => {
                let a = &*(p.unwrap() as *const ArrayBufferCell);
                (2, false, Some(a.ept_handle), 0, a.header.extra)
            }
            _ => (0, false, None, 0, 0),
        }
    };
    match ffi::tui_helper_view(kind, detached, start as u64, len as u64, &mut span).unwrap() {
        0 => None,
        1 | 2 => unsafe {
            vm.heap.ept.resolve_subslice(
                handle.unwrap(),
                ibex_heap::EPT_KIND_BUFFER,
                span[0] as usize,
                span[1] as usize,
            )
        }
        .map(<[u8]>::to_vec),
        _ => unreachable!(),
    }
}

fn category(v: JsValue) -> usize {
    if v.is_undefined() || v.is_null() {
        0
    } else if v.is_object() && v.as_ptr().is_some() {
        2
    } else {
        1
    }
}

#[derive(Default)]
struct Values {
    single: Option<String>,
    size: Option<usize>,
    flag: Option<bool>,
    many: Vec<String>,
}
fn property(vm: &mut Vm, obj: JsValue, key: &str, kind: u32) -> Result<Values, JsValue> {
    let mut state = [0; 4];
    let mut res = Values::default();
    let mut item = JsValue::UNDEFINED;
    let mut error = None;
    let (mut ok, mut arg) = (obj.is_object(), 0);
    loop {
        match next(&mut state, kind, ok, arg) {
            40 => {
                let atom = vm.roots.atoms.intern(key);
                item = get_prop_by_atom(vm, obj, atom);
                arg = category(item);
                match kind {
                    41 => {
                        let mut n = [0];
                        ok = ffi::tui_surface_mount(item.as_f64().unwrap_or(f64::NAN), &mut n)
                            .unwrap();
                        res.size = ok.then_some(n[0] as usize)
                    }
                    42 => {
                        res.flag = item.as_bool();
                        ok = res.flag.is_some();
                    }
                    _ => (),
                }
            }
            44 => match to_string_val(vm, item) {
                Ok(s) => res.single = Some(s),
                Err(e) => {
                    error = Some(e);
                    ok = false;
                }
            },
            45 => arg = vm.push_root(item),
            46 => arg = array_len(vm, vm.root_at(state[3] as usize).as_ptr().unwrap()),
            47 => {
                let ptr = vm.root_at(state[3] as usize).as_ptr().unwrap();
                item = array_get(vm, ptr, state[2] as usize);
                arg = category(item)
            }
            48 => match to_string_val(vm, item) {
                Ok(s) => res.many.push(s),
                Err(e) => {
                    error = Some(e);
                    ok = false;
                }
            },
            13 => vm.pop_roots(state[3] as usize),
            1 | 2 => return Ok(res),
            3 => return Err(error.unwrap()),
            _ => unreachable!(),
        }
    }
}
pub(super) fn opt_str_prop(
    vm: &mut Vm,
    obj: JsValue,
    key: &str,
) -> Result<Option<String>, JsValue> {
    property(vm, obj, key, 40).map(|v| v.single)
}
pub(super) fn opt_usize_prop(vm: &mut Vm, obj: JsValue, key: &str) -> Option<usize> {
    property(vm, obj, key, 41).unwrap().size
}
pub(super) fn opt_bool_prop(vm: &mut Vm, obj: JsValue, key: &str) -> Option<bool> {
    property(vm, obj, key, 42).unwrap().flag
}
pub(super) fn opt_str_array_prop(
    vm: &mut Vm,
    obj: JsValue,
    key: &str,
) -> Result<Vec<String>, JsValue> {
    property(vm, obj, key, 43).map(|v| v.many)
}

pub(super) fn extract_authority_from_origin(origin: &str) -> Option<String> {
    let mut dst = vec![0; origin.len()];
    let n = ffi::tui_serve_name(2, origin.as_bytes(), &mut dst).unwrap() as usize;
    (n != 0).then(|| String::from_utf8(dst[..n].to_vec()).unwrap())
}
pub(super) fn build_security_policy(
    hostname: &str,
    bound_addr: SocketAddr,
    allow: bool,
    origins: &[String],
    hosts: &[String],
) -> SecurityPolicy {
    let ip = bound_addr.ip().to_string();
    let mut raw = Vec::new();
    let mut ends = Vec::new();
    for s in [hostname, ip.as_str()]
        .into_iter()
        .chain(origins.iter().chain(hosts).map(String::as_str))
    {
        raw.extend(s.as_bytes());
        ends.push(raw.len().try_into().unwrap());
    }
    let mut table = vec![0; 256 + raw.len() * 4 + ends.len() * 10];
    loop {
        let n = ffi::tui_policy_make(
            bound_addr.port() as u32,
            origins.len().try_into().unwrap(),
            allow,
            &raw,
            &ends,
            &mut table,
        )
        .unwrap() as usize;
        assert_ne!(n, 0);
        if n <= table.len() {
            table.truncate(n);
            return SecurityPolicy { table };
        }
        table.resize(n, 0)
    }
}
