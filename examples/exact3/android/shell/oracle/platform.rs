// Compile the original renderer with test cfg to include the thermal variant.
include!(concat!(env!("ASH_ABI"), "/diagnostic.rs"));
fn main() {
    println!("pub fn test_ash_message() -> bool:\n\tvar line: FixedArray[u8, 80]=fixed_new()");
    let messages = [0, 1, 1234, u64::MAX]
        .map(Diagnostic::WindowTimeout)
        .into_iter()
        .chain([i32::MIN, -100, -1, 0, 1, 22, i32::MAX].map(Diagnostic::ThermalUnregister));
    for message in messages {
        let (thermal, bits) = match message {
            Diagnostic::WindowTimeout(n) => (false, n),
            Diagnostic::ThermalUnregister(n) => (true, n as u64),
        };
        let line = message.line();
        let n = line.len();
        let bytes = line.replace('\n', "\\x0a");
        println!("\tif ash_message(thermal: {thermal}, bits: 0x{bits:016x}, edit dest: line.as_mut_slice())!={n}: return false");
        println!("\tif not line.as_slice().take({n}).eq_at(0,b\"{bytes}\"): return false");
    }
    println!("\treturn true");
}
