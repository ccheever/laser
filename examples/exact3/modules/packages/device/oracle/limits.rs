fn limits(wide: &str) -> Value {
    let info = StaticDeviceInfo {
        os: wide.into(),
        arch: wide.into(),
        logical_cpus: 17,
    };
    let result = native::device_info_json(&info);
    assert_eq!(result["arch"], wide);
    assert_eq!(result["os"], wide);
    json!({"cpus":result["logicalCpus"],"os_bytes":result["os"].as_str().unwrap().len()})
}
