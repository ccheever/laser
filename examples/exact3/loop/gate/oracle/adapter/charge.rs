            let initial = [
                charged.to_bits(), estimated_waiting_ms, prerequisite_steps_ms,
                unit_ms, unit_wall_ms, 0, 0,
            ];
            let mut cost = initial;
            let debit = |cost:&mut [u64], checked| lo_abi::lo_gate_debit(
                cost, output.elapsed_ms, output.cpu_ms, budget.as_secs_f64().to_bits(),
                building, last, output.success, output.timed_out,
                Duration::from_millis(output.elapsed_ms) > allowance, checked,
            ).unwrap();
            let status = debit(&mut cost,true);
            assert_ne!(status,0);
            if status != 5 {
                // Commit only the prefix preceding the overflowing addition.
                *charged = f64::from_bits(cost[0]);
                estimated_waiting_ms = cost[1];
                prerequisite_steps_ms = cost[2];
                unit_ms = cost[3];
                unit_wall_ms = cost[4];
                // This operation inherits rustc's overflow-checks setting.
                let _ = std::hint::black_box(u64::MAX) + 1;
                cost = initial;
                assert_eq!(debit(&mut cost,false),5);
            }
            *charged = f64::from_bits(cost[0]);
            estimated_waiting_ms = cost[1];
            prerequisite_steps_ms = cost[2];
            unit_ms = cost[3];
            unit_wall_ms = cost[4];
            output.timed_out = cost[5] != 0;
            output.success = cost[6] != 0;
            if building && output.timed_out {
                build_stop = Some("while building");
            }
