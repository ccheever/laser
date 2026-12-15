pub fn discover_swift_sources(app_dir:&Path)->Result<Vec<PathBuf>,String>{
    bridge::directory(app_dir,&app_dir.join("modules/apple"),true)
}
