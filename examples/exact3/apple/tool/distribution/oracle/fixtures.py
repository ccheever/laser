"""Use the integration tests' own deterministic inputs without launching a simulator."""
def extract(root, examples):
    delivery=(root/"apple/tool/tests/delivery_simulator.rs").read_text()
    def part(a,b):
        return delivery[delivery.index(a):delivery.index(b)]
    sim=part("const DOMAIN:", "const OPTIONS:")+part("fn sha256(", "    fn timestamp(")+"}\n"
    sim+=part("fn plan(", "/// Hello with").replace("fn plan(", "pub fn plan(")
    sim+="""
pub fn config() -> serde_json::Value {
    let time_floor = 2_000_000_000u64;
    let root_text = Keys::new().root(time_floor);
    let origin = "http://127.0.0.1:49152/metadata.json";
"""
    sim+=part("    let bootstrap = json!", "    fs::write(app.join(")
    sim+="""
    let (cfg,_) = exact_delivery::DeliveryBootstrap::parse_and_validate_at(
        &serde_json::to_vec(&bootstrap).unwrap(), time_floor+120).unwrap();
    json!([cfg,serde_json::to_string(&cfg).unwrap()])
}
"""
    (examples/"sim.inc").write_text(sim)
    source=(root/"apple/tool/tests/sign_in.rs").read_text()
    maps=source[source.index("fn map("):source.index("#[test]")]+"""
pub fn maps() -> serde_json::Value {
"""
    maps+=source[source.index("    let names ="):source.index("    assert_eq!(linked(")]
    maps+="""
    let mut result = vec![];
    for input in [map("", &rows("<<dead>> ")), map(&rows("0x2000"), "")] {
        let mut out=vec![0u8];
        for symbol in ledger::live_symbols(&input).unwrap() {
            out.extend(((symbol.as_ptr() as usize - input.as_ptr() as usize) as u32).to_le_bytes());
            out.extend((symbol.len() as u32).to_le_bytes());
        }
        result.push(json!([input,out]));
    }
    json!(result)
}
"""
    (examples/"sign.inc").write_text(maps)
