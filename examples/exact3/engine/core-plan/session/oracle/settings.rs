mod settings {
    use super::*;
    use exact_core::layout_seam::Constraints;
    use exact_plan::{SlotsId, Value, ActionsId};
    use exact_core_plan::{Admitted, RootSettings};
    include!("setting_test.rs");
}

fn setting_candidates() {
    // The pinned store fixture also checks the dependent initializer,
    // a wrong type, an oversized stored list and a rejected write.
    settings::run();
    let trace = |attached: bool, rows: &[(u32,bool,bool)]| {
        let inputs = rows.iter().map(|&(id,persist,owned)|
            u64::from(id) | u64::from(persist)<<32 | u64::from(owned)<<33).collect::<Vec<_>>();
        let mut output = vec![0];
        if attached {
            for &(id,persist,owned) in rows {
                if persist && !owned { output.push(id.into()); }
            }
        }
        output[0] = output.len() as u64 - 1;
        record("settings",86,"",&inputs,&[attached as u64],0,&output);
    };
    for attached in [false,true] {
        trace(attached, &[]);
        for mask in 0..256 {
            let rows = [u32::MAX, 7, 0, 3].into_iter().enumerate()
                .map(|(i,id)| (id, mask & (1<<(2*i))!=0, mask & (2<<(2*i))!=0)).collect::<Vec<_>>();
            trace(attached,&rows);
        }
    }
}
