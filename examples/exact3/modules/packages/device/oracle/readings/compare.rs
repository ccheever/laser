fn check_readings() -> usize {
    use exact_module_door::streams::HostClockMode;
    use ConnectionKind as C;
    let mut seed = 0x53746d6fu64;
    let mut steps = 0;
    for i in 0..1_000_000usize {
        let x = sample(&mut seed);
        let t = if i % 17 == 0 { u64::MAX - 15 } else { x >> 1 };
        let mode = if i % 3 == 0 {
            HostClockMode::GraphicalFrame
        } else {
            HostClockMode::HeadlessSessionClock
        };
        let mut s = [0; 11];
        let mut r = k::DevReading::default();
        let mut host = DeviceMonitorSession::new(mode, t);
        assert!(k::dev_tick(&mut s, &mut r, 0, t, mode as u64).unwrap());
        for delay in [499, 500] {
            let time = t.saturating_add(delay);
            assert_eq!(
                host.settled_network(time).is_some(),
                k::dev_tick(&mut s, &mut r, 3, time, 0).unwrap()
            );
        }
        for value in [x, x >> 7] {
            let v = NetworkSnapshot {
                connection: [C::Unknown, C::None, C::Wifi, C::Cellular, C::Ethernet]
                    [value as usize % 5],
                is_internet_reachable: [None, Some(false), Some(true)][(value >> 4) as usize % 3],
                save_data: value & 1 != 0,
                expensive: value & 2 != 0,
            };
            host.push_network(t, v.clone());
            r.connection = v.connection as u32;
            r.reachable = v.is_internet_reachable.map_or(0, |x| x as u32 + 1);
            r.save = v.save_data as u32;
            r.expensive = v.expensive as u32;
            assert!(k::dev_tick(&mut s, &mut r, 1, t, 0).unwrap());
            let mut read = k::DevReading::default();
            assert!(k::dev_tick(&mut s, &mut read, 3, t, 0).unwrap());
            assert_eq!(host.settled_network(t), Some(v));
            assert_eq!(
                (read.connection, read.reachable, read.save, read.expensive),
                (r.connection, r.reachable, r.save, r.expensive)
            );
        }
        let level = match i % 16 {
            0 => -0.,
            1 => 0.,
            2 => f64::INFINITY,
            3 => f64::NEG_INFINITY,
            4 => f64::NAN,
            5 => f64::from_bits(1),
            6 => -f64::from_bits(1),
            _ => f64::from_bits(x),
        };
        let battery = BatterySnapshot {
            level,
            charging: x & 8 != 0,
            low_power_mode: x & 16 != 0,
        };
        r.level = level.to_bits();
        r.charging = battery.charging as u32;
        r.low = battery.low_power_mode as u32;
        host.push_battery(t, battery);
        assert!(k::dev_tick(&mut s, &mut r, 2, t, 0).unwrap());
        if i % 13 == 0 {
            host.destroy();
            assert!(k::dev_tick(&mut s, &mut r, 8, 0, 0).unwrap());
        }
        for delay in [15, 16, 17] {
            let time = t.saturating_add(delay);
            let mut read = k::DevReading::default();
            assert_eq!(
                host.network_armed_deadline(),
                k::dev_tick(&mut s, &mut read, 7, 0, 0)
                    .unwrap()
                    .then_some(read.deadline)
            );
            let got = host.poll_network_clock(time);
            assert_eq!(
                got.is_some(),
                k::dev_tick(&mut s, &mut read, 5, time, 0).unwrap()
            );
            if let Some(n) = got {
                assert_eq!(
                    (read.connection, read.reachable, read.save, read.expensive),
                    (
                        n.connection as u32,
                        n.is_internet_reachable.map_or(0, |x| x as u32 + 1),
                        n.save_data as u32,
                        n.expensive as u32
                    )
                );
            }
            let got = host.poll_battery_clock(time);
            assert_eq!(
                got.is_some(),
                k::dev_tick(&mut s, &mut read, 6, time, 0).unwrap()
            );
            if let Some(b) = got {
                assert_eq!(
                    (read.level, read.charging, read.low),
                    (
                        b.level.to_bits(),
                        b.charging as u32,
                        b.low_power_mode as u32
                    )
                );
            }
        }
        steps += 1;
    }
    steps
}
