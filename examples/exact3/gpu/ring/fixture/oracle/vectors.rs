use exact_gpu_device::*;
use exact_gpu_ring_fixture::*;
fn bytes(b: &[u8]) -> String {
    b.iter().map(|v| format!("\\x{v:02x}")).collect()
}
fn result(s: &Session) -> String {
    let n = output_len(s);
    let b = unsafe { std::slice::from_raw_parts(output(s), n as usize) };
    format!(
        "rf_output(w.as_slice())=={n} and rf_arena(w.as_slice())=={} and rf_staged(w.as_slice())=={} and d.as_slice().eq_at(0,b\"{}\")",
        output_arena_len(s),
        output_staged(s),
        bytes(b)
    )
}
fn begin(name: &str, g: u32) -> *mut Session {
    println!(
        "pub fn test_{name}() -> bool:\n\tvar w: FixedArray[u32,16384]=fixed_new()\n\tvar d: FixedArray[u8,8192]=fixed_new()\n\tif not rf_new(edit w: w.as_mut_slice(), g: {g}): return false"
    );
    session_new(g)
}
fn submit(s: &mut Session, i: usize, b: &[u8], commit: Option<u32>) {
    let id = u64::MAX - i as u64;
    let n = b.len();
    unsafe {
        std::ptr::copy_nonoverlapping(b.as_ptr(), input(s, n as u32), n);
    }
    let ok = prepare(s, id);
    println!(
        "\tif not rf_input(edit w: w.as_mut_slice(), edit data: data.as_mut_slice(), n: {n}): return false\n\tif rf_prepare(edit w: w.as_mut_slice(), src: b\"{}\", id: {id}, web: false, edit dst: d.as_mut_slice())!={ok}: return false\n\tif not ({}): return false",
        bytes(b),
        result(s)
    );
    if let Some(c) = commit {
        finish(s, c);
        println!("\tlet f{i}=rf_finish(edit w: w.as_mut_slice(), commit: {c})");
    }
}
fn main() {
    let mut g = 19u32;
    for (i, (kind, k)) in [
        (0, 0),
        (1, 0),
        (2, 0),
        (3, 0),
        (3, 17),
        (5, 0),
        (6, 0),
        (7, 0),
        (10, 0),
        (11, 0),
        (12, 0),
        (13, 0),
        (14, 0),
        (15, 0),
        (16, 0),
        (16, 1),
        (16, 7),
        (17, 0),
        (17, 12),
    ]
    .into_iter()
    .enumerate()
    {
        g = g.wrapping_mul(1664525).wrapping_add(1013904223);
        let p = begin(&format!("case_{i}"), g);
        let s = unsafe { &mut *p };
        fixture(s, g, kind, k);
        let b = encode(&case(g, kind, k));
        assert_eq!(
            unsafe { std::slice::from_raw_parts(output(s), output_len(s) as usize) },
            b
        );
        let size = b.len();
        println!(
            "\tif rf_fixture(edit w: w.as_mut_slice(), g: {g}, kind: {kind}, k: {k}, edit dst: d.as_mut_slice().take_mut({}))!={size}: return false\n\tif rf_output(w.as_slice())!=0 or d[0]!=0: return false\n\tlet n=rf_fixture(edit w: w.as_mut_slice(), g: {g}, kind: {kind}, k: {k}, edit dst: d.as_mut_slice().take_mut({size}))\n\treturn n=={size} and {}",
            size - 1,
            result(s)
        );
        unsafe {
            session_free(p);
        }
    }
    std::panic::set_hook(Box::new(|_| {}));
    for k in [4, 8, 9, 18, u32::MAX] {
        let err = std::panic::catch_unwind(|| case(0, k, 0)).unwrap_err();
        let msg = err
            .downcast_ref::<&str>()
            .copied()
            .or_else(|| err.downcast_ref::<String>().map(String::as_str))
            .unwrap();
        println!(
            "pub fn test_bad_{k}() -> bool:\n\tvar d: FixedArray[u8,96]=fixed_new()\n\treturn rf_case(g: 0, kind: {k}, k: 0, edit dst: d.as_mut_slice())==0 and rf_unknown(kind: {k}, edit dst: d.as_mut_slice())=={} and d.as_slice().eq_at(0,b\"{msg}\")",
            msg.len()
        );
    }
    for (i, (g, id, side, slot)) in [
        (0, 0, 0, 0),
        (u32::MAX, 9, u32::MAX, 42949672),
        (7, 11, 128, 4),
    ]
    .into_iter()
    .enumerate()
    {
        let p = begin(&format!("surface_{i}"), 1);
        let s = unsafe { &mut *p };
        fixture_surface(s, g, id, side, slot);
        println!(
            "\tlet n=rf_surface_frame(edit w: w.as_mut_slice(), g: {g}, id: {id}, side: {side}, slot: {slot}, checked: true, edit dst: d.as_mut_slice())\n\treturn n=={} and {}",
            output_len(s),
            result(s)
        );
        unsafe {
            session_free(p);
        }
    }
    let p = begin("transaction", 7);
    let s = unsafe { &mut *p };
    println!("\tvar data: FixedArray[u8,8192]=fixed_new()");
    fixture(s, 7, 2, 0);
    println!(
        "\tlet made=rf_fixture(edit w: w.as_mut_slice(), g: 7, kind: 2, k: 0, edit dst: d.as_mut_slice())"
    );
    let create = encode(&case(7, 2, 0));
    let write = encode(&case(7, 3, 4));
    let stale = encode(&case(1, 3, 4));
    for (i, (b, c)) in [
        (&create, None),
        (&vec![], Some(1)),
        (&write, None),
        (&create, Some(0)),
        (&write, None),
        (&create, Some(2)),
        (&create, Some(0)),
        (&write, Some(1)),
        (&stale, None),
        (&vec![1; 10], None),
        (&encode(&case(7, 3, 3)), None),
    ]
    .into_iter()
    .enumerate()
    {
        submit(s, i, b, c);
    }
    let shader = encode(&Frame {
        commands: vec![Command::CreateShaderModule(
            Handle::new(17, 7),
            ByteRange {
                offset: 0,
                length: 1,
            },
            Capabilities(4),
        )],
        bytes: vec![65],
    });
    submit(s, 11, &shader, None);
    set_capabilities(s, 4);
    println!("\tlet caps=rf_caps(edit w: w.as_mut_slice(), bits: 4)");
    submit(s, 12, &shader, Some(0));
    println!(
        "\treturn rf_free(edit w: w.as_mut_slice()) and not rf_free(edit w: w.as_mut_slice())"
    );
    unsafe {
        session_free(p);
    }
    for attach in [0, 1, 2] {
        let p = begin(&format!("attach_{attach}"), 2);
        let s = unsafe { &mut *p };
        println!("\tvar data: FixedArray[u8,8192]=fixed_new()");
        let scene = encode(&exact_gpu_web_fixture::scene_at(
            2,
            SurfaceId(55),
            Size {
                width: 8,
                height: 8,
            },
            3,
        ));
        if attach == 0 {
            surface(s, 55, 1);
            println!("\tlet a=rf_surface(edit w: w.as_mut_slice(), id: 55, attached: 1)");
        }
        surface(s, 55, attach);
        println!("\tlet b=rf_surface(edit w: w.as_mut_slice(), id: 55, attached: {attach})");
        submit(s, 0, &scene, Some(1));
        println!("\treturn true");
        unsafe {
            session_free(p);
        }
    }
    print!("{}", include_str!("private.lsrk"));
}
