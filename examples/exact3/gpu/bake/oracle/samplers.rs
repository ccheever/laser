use crate::direct_samplers;
const NORMAL: &str = "SamplerState nagaSamplerHeap[2048]: register(s0, space0);\nStructuredBuffer<uint> nagaGroup1SamplerIndexArray : register(t1, space254);\nstatic const SamplerState s = nagaSamplerHeap[nagaGroup1SamplerIndexArray[5]]";
const CMP: &str = "SamplerComparisonState nagaComparisonSamplerHeap[2048]: x\nStructuredBuffer<uint> gi : register(t+4294967295, space254);\nstatic const SamplerComparisonState cmp = nagaComparisonSamplerHeap[gi[+000]];";
fn answer(src: &str) -> (bool, String) {
    match direct_samplers(src) {
        Ok(s) => (true, s),
        Err(e) => (false, e),
    }
}
pub fn vectors() {
    let mut cases = vec![
        NORMAL.to_string(),
        format!("{NORMAL};"),
        CMP.to_string(),
        format!("{NORMAL};\n{CMP}\n"),
        format!("{NORMAL}\nfloat4 f() {{}}"),
        format!("{NORMAL};").replace("Group1", "Group2"),
    ];
    for text in [
        "",
        "a",
        "\r",
        "\r\n",
        "\n🪷\r\n\n",
        "float4 f() { return nagaSamplerHeap[0]; }",
        "nagaComparisonSamplerHeap",
        "SamplerIndexArray",
        "static const SamplerState ",
        "static const SamplerState a = b",
        "static const SamplerState s = nagaSamplerHeap[a];",
        "static const SamplerState s = nagaSamplerHeap[g[1]];",
        "static const SamplerComparisonState a = nope",
        "StructuredBuffer<uint> g : register(t, space254);",
        "StructuredBuffer<uint> ",
        "StructuredBuffer<uint> a : register(t1, space253);",
    ] {
        cases.push(text.to_string());
    }
    for x in [
        "-1",
        "/",
        "a",
        "9",
        "0",
        "",
        "+",
        "+1",
        "1234567890123",
        "4294967295",
        "4294967296",
    ] {
        cases.push(CMP.replace("+000", x));
        cases.push(CMP.replace("+4294967295", x));
    }
    cases.push(format!("StructuredBuffer<uint> x : register(t1, space254);\n{}\nstatic const SamplerState s = nagaSamplerHeap[x[5]];","StructuredBuffer<uint> x : register(t2, space254);"));
    for s in cases {
        let (ok, text) = answer(&s);
        println!(
            "sampler {} {} {}",
            crate::hex(s.as_bytes()),
            ok,
            crate::hex(text.as_bytes())
        );
    }
}
pub fn scale() {
    let mut seed = 0x76251u32;
    let mut random = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed >> 8
    };
    let choices = [
        "",
        "+",
        "-",
        "0",
        "3",
        "abc",
        "4294967296",
        "4294967295",
        "\r",
        "\n",
        "00",
        "🍂",
        "\0",
        "\x01",
        "[",
    ];
    let mut dst = [0u8; 1024];
    let mut n = 0;
    for _ in 0..1000000 {
        let mut pick = || choices[random() as usize % choices.len()];
        let x = pick();
        let y = pick();
        let z = pick();
        let s = match random() % 7 {
            6 => {
                let mut key = "a".repeat(64).into_bytes();
                if n % 2 == 1 { key[(n / 2) % 64] = b'b'; }
                let key = String::from_utf8(key).unwrap();
                format!("StructuredBuffer<uint> {} : register(t7, space254);\nstatic const SamplerState s = nagaSamplerHeap[{key}[1]];", "a".repeat(64))
            }
            0 => format!("{x}\r\n{NORMAL}{y}\n{z}"),
            1 => format!(
                "StructuredBuffer<uint> {x} : register(t{y}, space254);\nstatic const SamplerState s = nagaSamplerHeap[{x}[{z}]];"
            ),
            2 => CMP
                .replace("+000", z)
                .replace("gi", x)
                .replace("+4294967295", y),
            3 => format!("static const SamplerState {x} = {y}[{z}];"),
            4 => format!("{x}\n{y}\r{z}"),
            _ => format!(
                "StructuredBuffer<uint> g : register(t{}, space254);\nstatic const SamplerState s = nagaSamplerHeap[g[{}]];{z}",
                random(),
                random()
            ),
        };
        let (ok, text) = answer(&s);
        let result = crate::ffi::gb_samplers(s.as_bytes(), &mut dst).unwrap();
        assert_eq!(result, ((!ok as u64) << 32) | text.len() as u64, "{s:?}");
        assert_eq!(&dst[..text.len()], text.as_bytes(), "{s:?}");
        n += 1;
    }
    println!("{n}");
}
