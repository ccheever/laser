        let mut config = None;
        let mut plan = None;
        let mut error = None;
        let mut list = false;
        let read = CollectionPlan::decode_extended;
        let mut op = 0;
        loop {
            op = crate::k::ao_opening(op, error.is_none(), cfg!(target_os="android")).unwrap();
            match op {
                0 => return Err(error.unwrap()),
                1 => match read_record(record) {
                    Ok(value) => config = Some(value),
                    Err(e) => error = Some(e),
                },
                2 => match CollectionPlan::decode_with_account(&envelope, Admission::Open, read) {
                    Ok(value) => plan = Some(value),
                    Err(e) => error = Some(e.to_string()),
                },
                #[cfg(not(target_os = "android"))]
                3 => list = exact_apple_session::plan_has_list(plan.as_ref().unwrap().plan()),
                4 => break,
                _ => unreachable!(),
            }
        }
        let (auth, grants) = config.unwrap();
        let mut policy = [0;2];
        let pairs = crate::k::ao_launch(list, &mut policy).unwrap();
        #[cfg(not(target_os = "android"))]
        let row_pairs = pairs.then(exact_apple_session::default_row_pairs);
