pub(super) fn entries(dir:&Path)->Result<Vec<PathBuf>,String>{
    super::bridge::directory(dir,dir,false)
}
