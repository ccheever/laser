use exact_module_door::streams::HostClockMode;
use exact_pkg_device::*;
include!("common.rs");
fn pack(v: &NetworkSnapshot) -> u64 {
    v.connection as u64
        | (v.is_internet_reachable.map_or(0, |x| 1 + x as u64) << 3)
        | ((v.save_data as u64) << 5)
        | ((v.expensive as u64) << 6)
}
fn main() {
    reducers();
    edges();
    let mut seed = 71u32;
    for i in 0..27 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let v = match i {
            0 => 85.,
            1 => 0.,
            2 => 100.,
            20 => -0.,
            21 => f64::NAN,
            22 => f64::INFINITY,
            23 => f64::NEG_INFINITY,
            24 => f64::from_bits(100f64.to_bits() - 1),
            25 => f64::from_bits(100f64.to_bits() + 1),
            26 => f64::from_bits(1),
            _ => (seed % 200) as f64 - 50.,
        };
        let (a, b) = (i % 2 == 0, i % 3 == 1);
        let r = normalize_android_battery(v, a, b);
        let expected = if r.level.is_nan() {
            "x!=x".into()
        } else {
            format!("f64_to_bits(x)=={}", r.level.to_bits())
        };
        println!("pub fn test_bat{i}() -> bool:\n\tvar f: FixedArray[u8,2]=fixed_new()\n\tlet x=dev_battery(level: f64_from_bits({}), charging: {a}, low: {b}, edit flags: f.as_mut_slice())\n\treturn {expected} and f[0]=={} and f[1]=={}",v.to_bits(),r.charging as u8,r.low_power_mode as u8);
    }
    for (i, mode) in [
        HostClockMode::HeadlessSessionClock,
        HostClockMode::GraphicalFrame,
    ]
    .into_iter()
    .enumerate()
    {
        let mut m = DeviceMonitorSession::new(mode, 100);
        println!("pub fn test_clock{i}() -> bool:\n\tvar s: FixedArray[u64,11]=fixed_new()");
        let call = |op: u32, t: u64, x: u64, f: u64, result: u64| {
            println!("\tif dev_monitor(edit s: s.as_mut_slice(), op: {op}, now: {t}, value: {x}, flags: {f})!={result}: return false")
        };
        call(0, 100, mode as u64, 0, 1);
        for t in [0, 200, 599, 600] {
            call(3, t, 0, 0, m.settled_network(t).is_some() as u64)
        }
        call(4, 0, 0, 0, m.is_settled() as u64);
        for (t, connection, save_data) in [
            (10, ConnectionKind::Cellular, true),
            (15, ConnectionKind::Wifi, false),
        ] {
            let v = NetworkSnapshot {
                connection,
                is_internet_reachable: Some(true),
                save_data,
                expensive: save_data,
            };
            call(1, t, pack(&v), 0, 1);
            m.push_network(t, v);
            call(7, 0, 0, 0, m.network_armed_deadline().is_some() as u64);
            if let Some(d) = m.network_armed_deadline() {
                println!("\tif s[8]!={d}: return false")
            }
        }
        let bat = normalize_android_battery(85., true, false);
        call(2, 11, bat.level.to_bits(), 1, 1);
        m.push_battery(11, bat);
        for t in [25, 26, 27, 28] {
            let v = m.poll_network_clock(t);
            call(5, t, 0, 0, v.is_some() as u64);
            if let Some(v) = v {
                println!("\tif s[4]!={}: return false", pack(&v))
            }
            let b = m.poll_battery_clock(t);
            call(6, t, 0, 0, b.is_some() as u64);
            if let Some(b) = b {
                println!("\tif s[5]!={} or s[6]!=1: return false", b.level.to_bits())
            }
        }
        call(1, u64::MAX, 16, 0, 1);
        m.push_network(
            u64::MAX,
            NetworkSnapshot {
                connection: ConnectionKind::Unknown,
                is_internet_reachable: Some(true),
                save_data: false,
                expensive: false,
            },
        );
        if let Some(d) = m.network_armed_deadline() {
            println!("\tif s[8]!={d}: return false")
        }
        call(3, 0, 0, 0, m.settled_network(0).is_some() as u64);
        call(8, 0, 0, 0, 1);
        m.destroy();
        call(9, 0, 0, 0, m.is_destroyed() as u64);
        call(1, 30, 9, 0, 0);
        call(7, 0, 0, 0, m.network_armed_deadline().is_some() as u64);
        println!("\treturn s[4]=={}", pack(&m.settled_network(600).unwrap()));
    }
}
fn edges() {
    use ConnectionKind::*;
    for (i, connection) in [Unknown, None, Wifi, Cellular, Ethernet]
        .into_iter()
        .enumerate()
    {
        for (j, r) in [Option::None, Some(false), Some(true)]
            .into_iter()
            .enumerate()
        {
            let v = NetworkSnapshot {
                connection,
                is_internet_reachable: r,
                save_data: i % 2 == 0,
                expensive: true,
            };
            let s = native::network_state_json(&v).to_string();
            let n = s.len();
            println!("pub fn test_network{i}_{j}() -> bool:\n\tvar dst: FixedArray[u8,{n}]=fixed_new()\n\tif dev_network_state_json(connection: {i}, reachable: {j}, save: {}, edit dst: dst.as_mut_slice())!={n}: return false\n\treturn base_compare(a: dst.as_slice(), b: b{s:?})==0",v.save_data);
        }
    }
    let s = native::device_info_json(&StaticDeviceInfo {
        arch: "arm64".into(),
        os: "ios".into(),
        logical_cpus: 4,
    })
    .to_string();
    let n = s.len();
    println!("pub fn test_info() -> bool:\n\tvar dst: FixedArray[u8,{n}]=fixed_new()\n\tif dev_device_info_json(os: b\"ios\", arch: b\"arm64\", cpus: 4, edit dst: dst.as_mut_slice())!={n}: return false\n\treturn base_compare(a: dst.as_slice(), b: b{s:?})==0");
}
