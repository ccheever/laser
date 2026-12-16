            let mut cost = [
                charged.to_bits(), estimated_waiting_ms, prerequisite_steps_ms,
                unit_ms, unit_wall_ms, 0, 0,
            ];
            assert!(lo_abi::lo_gate_charge(
                &mut cost, output.elapsed_ms, output.cpu_ms, budget.as_secs_f64().to_bits(),
                building, last, output.success, output.timed_out,
                Duration::from_millis(output.elapsed_ms) > allowance,
            ).unwrap());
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
