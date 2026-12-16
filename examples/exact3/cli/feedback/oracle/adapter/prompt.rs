fn prompt_dev_tty(prompt: &str) -> Result<bool, String> {
    #[cfg(unix)]
    {
        use std::io::{BufRead, BufReader};
        let mut tty = OpenOptions::new()
            .read(true)
            .write(true)
            .open("/dev/tty")
            .map_err(|_| "no interactive /dev/tty available".to_owned())?;
        write!(tty, "{prompt}").map_err(|e| e.to_string())?;
        tty.flush().map_err(|e| e.to_string())?;
        let mut line = String::new();
        BufReader::new(tty)
            .read_line(&mut line)
            .map_err(|e| e.to_string())?;
        Ok(confirmed(&line))
    }
    #[cfg(not(unix))]
    {
        let _ = prompt;
        Err("interactive confirmation requires Unix /dev/tty".into())
    }
}
