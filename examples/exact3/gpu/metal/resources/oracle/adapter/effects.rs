fn clamp_failure(overflow: bool) -> String {
    let mut bytes = [0; 64];
    let n = gm_resource_effects::gm_flight_failure(overflow, &mut bytes).unwrap();
    String::from_utf8(bytes[..n as usize].to_vec()).unwrap()
}
