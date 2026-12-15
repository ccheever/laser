// The last call models both possible responses from the platform owner.
mod win32 {
    pub fn run(_plan: exact_plan::Plan) -> Result<(), String> {
        if std::env::var_os("WINDOW_FAIL").is_some() {
            Err("launch refused".to_owned())
        } else {
            Ok(())
        }
    }
}
