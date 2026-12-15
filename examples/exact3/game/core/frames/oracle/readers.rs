fn main() {
    for n in [1000, 64000] {
        for scan in [false, true] {
            let result =
                resource_user_range_law(n, scan.then_some(PresentFault::ScanResourceUsers));
            if let Err(msg) = &result {
                assert!(msg.contains("resource user lookup took"));
            }
            let sparse = high_scope_law(n, scan.then_some(PresentFault::DenseScopes));
            if let Err(msg) = &sparse {
                assert!(msg.contains("present scope touched"));
            }
            println!("{n} {scan} {} {}", result.is_ok(), sparse.is_ok());
        }
    }
}
