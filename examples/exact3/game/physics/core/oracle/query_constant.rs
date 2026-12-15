fn main() {
    let f = pc_bridge::ffi::pc_query_filter_all().unwrap();
    let except = if f.has_except {
        format!("Some(EntityKey {{ index: {}, generation: {} }})", f.except >> 32, f.except as u32)
    } else {
        "None".into()
    };
    println!("Self {{ layers: {}, include_sensors: {}, except: {} }}", f.layers, f.include_sensors, except);
}
