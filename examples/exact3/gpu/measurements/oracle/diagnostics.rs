// Generate expected public panic payloads solely from the pristine module.
#[path = "stock/admission.rs"]
mod stock;
fn lit(s: &str) -> String {
    format!(
        "b\"{}\"",
        s.bytes().map(|b| format!("\\x{b:02x}")).collect::<String>()
    )
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for (i, s) in [
        " ",
        "x",
        "x p",
        "x +",
        "x 18446744073709551616",
        "x 0",
        "x 1",
        "x 1 y",
        "x 1 y z",
        "x 1 a 1,,2 0",
        "x 1 a 1,x,2 0",
        "x 1 a 1,nan,2 0",
        "x 1 a 1,-2,2 0",
        "x 1 a -0,000.01,1e18,5e-324,1062500000000000.25 1",
        "x 1 y 1.23456e-5,1.23456e25 0",
        "x 1 y 0.0001,0.00001,1e15,1e16,100.01,-0.0,1e300 0",
        "x 1 a 1,2,3 2,3,4",
        "launch 4 x 41,0,0 - 3",
        "launch 2 x - - 0",
        "launch 1 cold - - a",
        "launch 1 cold - - -inf",
        "launch 1 cold - - 1 2",
        "launch 1 cold - - 1 2 -1",
        "launch 4 cold - - 1",
        "launch 1 cold - - 2 1 3",
        "launch 1 cold - - 1\nlaunch 1 cold - - 2",
        "frame 1 x 1,0,0 0,0,0 1,0,2 1,0,2 0,0,0 0,0,0 1,0,1 2,0,3 0,0,0",
        "frame 1 heavy 1,0,0 0,0,0 1,2,3 1,0,2 0,0,0 0,0,0 1,0,1 2,0,3 0,0,0",
        "launch 1 cold - - 0\nlaunch 1 wgpu - - 1",
        "launch 1 cold - - 0 0 0\nlaunch 1 wgpu - - 1 1 0",
    ]
    .into_iter()
    .enumerate()
    {
        let vk = s.contains("0 0 0\n");
        let error = std::panic::catch_unwind(|| {
            if vk {
                stock::vulkan(s).findings
            } else {
                stock::findings(s)
            }
        })
        .unwrap_err();
        let msg = error
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| error.downcast_ref::<&str>().copied())
            .unwrap();
        println!(
            "pub fn test_error_{i}() -> bool:\n\treturn gm_expect_error(s: {}, mode: {}, expected: {})",
            lit(s),
            if vk { 5 } else { 4 },
            lit(msg)
        );
    }
}
