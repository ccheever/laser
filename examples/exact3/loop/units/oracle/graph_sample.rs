fn lo_package(dependencies: impl Iterator<Item = String>) -> Package {
    Package {
        directory: String::new(),
        member: false,
        edition: String::new(),
        targets: Vec::new(),
        dependencies: dependencies.collect(),
        closure: Default::default(),
        workspace_keys: Default::default(),
    }
}
