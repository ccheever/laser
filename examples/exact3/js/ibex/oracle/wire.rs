use super::*;
use std::io::Write;

fn result(bytes: &[u8]) -> u64 {
    let Err(RuntimeFault::BadArguments { detail: s }) = validate_plan_list_bytes(bytes) else {
        return 0;
    };
    let numeric = || {
        s.split_whitespace()
            .find_map(|x| x.parse::<u64>().ok())
            .unwrap()
            << 32
    };
    match s.as_str() {
        "truncated plan argument bytes" => 1,
        "arguments are not one plan list value" => 2,
        "non-finite number argument" => 3,
        "invalid UTF-8 string argument" => 6,
        "argument nests deeper than 64" => 7,
        _ if s.starts_with("unknown argument value tag ") => 4 | numeric(),
        _ if s.starts_with("argument collection count ") => 5 | numeric(),
        _ if s.starts_with("trailing ") => 8 | numeric(),
        _ => panic!("{s}"),
    }
}

#[test]
fn wire_vectors() {
    let mut f = std::fs::File::create(std::env::var("IBX_WIRE").unwrap()).unwrap();
    let mut inputs = vec![vec![], vec![3], vec![6, 0, 0, 0, 0, 0]];
    let mut payloads = vec![
        vec![0],
        vec![1, 255],
        vec![2, 1, 0, 0, 0, 255],
        vec![3],
        vec![4],
        vec![5, 3],
        vec![6, 0, 0, 0, 0],
        vec![7, 2, 0, 0, 0, 4, 3],
        vec![255],
        vec![6, 255, 255, 255, 255],
    ];
    for n in [63, 64] {
        let mut arg = vec![5; n];
        arg.push(0);
        arg.extend(1.0f64.to_le_bytes());
        payloads.push(arg);
    }
    for n in [f64::NAN, f64::INFINITY, -0.0] {
        payloads.push([&[0][..], &n.to_le_bytes()].concat());
    }
    let mut seed = 5157721u32;
    for len in 1..52 {
        let mut payload = vec![(len % 9) as u8];
        for _ in 0..len {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            payload.push((seed >> 24) as u8);
        }
        payloads.push(payload);
    }
    for v in payloads {
        let mut b = vec![6, 1, 0, 0, 0];
        b.extend(v);
        inputs.push(b);
    }
    // Completing the first nested list must resume the outer list.
    inputs.push(vec![6, 2, 0, 0, 0, 6, 1, 0, 0, 0, 3, 4]);
    inputs.push(vec![6, 2, 0, 0, 0, 6, 1, 0, 0, 0, 3, 255]);
    for (i, b) in inputs.iter().enumerate() {
        let bytes = b.iter().map(|x| format!("\\x{x:02x}")).collect::<String>();
        writeln!(f,"@export_abi\npub fn test_ibx_frame_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn ibx_list(b\"{bytes}\")=={}",result(b)).unwrap();
    }
    writeln!(
        f,
        "@export_abi\npub fn test_ibx_limits() -> bool:\n\tfacets no_gc, fuel"
    )
    .unwrap();
    let mut tight = ReplyWriter::new(65);
    tight.extend(&[0; 64]).unwrap();
    tight.push(0).unwrap();
    writeln!(
        f,
        "\tif ibx_room(used: 64, cap: 64, limit: 65, extra: 1)!={}: return false",
        tight.out.capacity()
    )
    .unwrap();
    for n in [0, 1, 63, 64, 65, 66, 128, 129, MAX_COUNT, MAX_COUNT + 1] {
        let mut w = ReplyWriter::new(129);
        let target = if w.make_room(n).is_ok() {
            w.out.capacity()
        } else {
            0
        };
        writeln!(
            f,
            "\tif ibx_room(used: 0, cap: 64, limit: 129, extra: {n})!={target}: return false"
        )
        .unwrap();
        for stride in [1, 5, usize::MAX] {
            let ok = ReplyWriter::new(usize::MAX)
                .check_collection_budget(n, stride)
                .is_ok();
            writeln!(f,"\tif ibx_collection(used: 0, limit: 18446744073709551615, count: {n}, stride: {stride})!={ok}: return false").unwrap();
        }
    }
    writeln!(f, "\tvar buf: FixedArray[u8, 20]=fixed_new()").unwrap();
    for n in [0, 1, 10, 999999, 1000000, usize::MAX] {
        let mut b = [0; 20];
        let s = format_index(n, &mut b);
        writeln!(
            f,
            "\tif ibx_index(index: {n}, edit buf: buf.as_mut_slice())!={}: return false",
            20 - s.len()
        )
        .unwrap();
        for (i, byte) in s.bytes().enumerate() {
            writeln!(f, "\tif buf[{}]!={byte}: return false", 20 - s.len() + i).unwrap();
        }
    }
    writeln!(f, "\treturn true").unwrap();
    for deadline in [true, false] {
        let mut vm = Vm::new(ibex_vm::VmConfig::default()).unwrap();
        vm.set_fuel_budget(1 << 40);
        if deadline {
            vm.set_deadline(Some(
                std::time::Instant::now() + std::time::Duration::from_secs(600),
            ));
        }
        let mut w = ReplyWriter::new(0);
        let start = vm.fuel_spent();
        for i in 0..2051 {
            w.charge(&mut vm, i).unwrap();
        }
        let pending = w.pending_fuel;
        w.finish(&mut vm, 19).unwrap();
        writeln!(f,"@export_abi
pub fn test_ibx_meter_{deadline}() -> bool:
	facets no_gc, fuel
	var state: FixedArray[u64, 3]=fixed_new()
	var calls: u32=0
	var fuelled: u64=0
	for i in 0..<2051:
		if ibx_charge(edit state: state.as_mut_slice(), units: as_u64(i), deadline: {deadline}, flush: false):
			calls+=1
			fuelled+=state[2]
	if state[1]!={pending}: return false
	if not ibx_charge(edit state: state.as_mut_slice(), units: 19, deadline: {deadline}, flush: true): return false
	return calls+1=={} and fuelled+state[2]=={} and state[1]==0 and state[0]=={}",w.vm_charges,vm.fuel_spent()-start,w.steps).unwrap();
    }

    writeln!(f, "@export_abi\npub fn test_ibx_minimums() -> bool:").unwrap();
    for (tag, shape) in [
        None,
        Some(Shape::Number),
        Some(Shape::Bool),
        Some(Shape::String),
        Some(Shape::List(Shape::Unit.into())),
        Some(Shape::Record(exact_js_value::RecordFields::new(vec![]))),
        Some(Shape::Unit),
        Some(Shape::Option(Shape::Unit.into())),
    ]
    .into_iter()
    .enumerate()
    {
        writeln!(
            f,
            "\tif ibx_element_width({tag})!={}: return false",
            min_elem_bytes(shape.as_ref())
        )
        .unwrap();
    }
    for count in [0, 1, 1024, 1025, 67108864] {
        writeln!(
            f,
            "\tif ibx_reserve({count})!={}: return false",
            count.min(RESERVE)
        )
        .unwrap();
    }
    writeln!(f, "\treturn true").unwrap();
    for (i, (bytes, arity)) in [
        (vec![6, 0, 0, 0, 0], 0),
        (vec![6, 2, 0, 0, 0, 3, 3], 2),
        (vec![6, 1, 0, 0, 0, 3], 0),
        (vec![6, 2, 0, 0, 0, 3, 255], 2),
        (vec![6, 1, 0, 0, 0, 3, 3], 1),
    ]
    .into_iter()
    .enumerate()
    {
        let mut vm = Vm::new(ibex_vm::VmConfig::default()).unwrap();
        let saved = vm.roots.handles.len();
        let decoded =
            decode_plan_bytes_args_to_vm(&mut vm, &bytes, Some(&vec![Shape::Unit; arity]));
        assert_eq!(saved, vm.roots.handles.len());
        let terminal = match decoded {
            Ok(_) => 4,
            Err(RuntimeFault::BadArguments { detail }) if detail.starts_with("expected ") => 6,
            Err(_) => 5,
        };
        let n = bytes[1] as usize;
        writeln!(f,"@export_abi\npub fn test_ibx_root_{i}() -> bool:\n\tfacets no_gc, fuel\n\tvar c: FixedArray[u64, 1]=fixed_new()").unwrap();
        let mut done = 0;
        let mut ok = true;
        let mut j = 0;
        loop {
            let next = if !ok {
                5
            } else if done == 0 && arity != n {
                6
            } else if done == 3 {
                4
            } else if done == 1 {
                2
            } else if j < n {
                1
            } else {
                3
            };
            writeln!(f,"\tif ibx_args(edit cursor: c.as_mut_slice(),count: {n},arity: {arity},shaped: true,done: {done},ok: {ok})!={next}: return false").unwrap();
            if next >= 4 {
                assert_eq!(terminal, next);
                break;
            }
            done = next;
            if done == 1 {
                ok = bytes[5 + j] == 3;
                j += 1;
            }
            if done == 3 {
                ok = bytes.len() == 5 + n;
            }
        }
        writeln!(f, "\treturn true").unwrap();
    }
}
