// Fixed native vectors also compared with the real Rust fold in row_inputs.rs.
// Wasm's JS number bridge does not preserve signaling NaNs.
mod k { include!("trial.rs"); }
fn main() {
    let signal = f64::from_bits(0x7ff6746e449a7ced);
    let quiet = 0x7ffe746e449a7ced;
    for (now, kind, verdict, ms, bits) in [
        (signal,1,11,1.,signal.to_bits()),
        (signal,1,0,f64::NAN,quiet),
        (signal,1,0,1.,quiet),
        (1.,2,1,signal,signal.to_bits()),
        (-0.,1,1,0.,(-0f64).to_bits()),
        (-0.,1,0,0.,0f64.to_bits()),
    ] {
        assert_eq!(k::ses_cli_clock_time(now,kind,verdict,ms).unwrap().to_bits(),bits);
    }
}
