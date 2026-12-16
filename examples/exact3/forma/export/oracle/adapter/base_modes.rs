    let base_of=|modes:&Modes|->Modes{
        let data=refs::tape(&json!([axes,modes]));
        let raw=refs::receive(|dst|laser_forma::forma_export_base_modes(&data,dst).unwrap());
        let mut r=crate::View(&raw);
        let mut result=vec![];
        while !r.0.is_empty(){result.push((r.text(),r.text()))}
        result
    };
