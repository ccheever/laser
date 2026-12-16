"""Instrument generated bindings inside the disposable integration tree only."""
import re


def traced(bindings):
    pattern = r'(?m)^pub fn (cp_\w+)\(.*\) -> Result<.*> \{$'
    def insert(match):
        name=match[1]
        return match[0]+'''
    #[cfg(not(exact_core_no_std))]
    {
        static BYPASS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if *BYPASS.get_or_init(|| std::env::var("CP_STYLES_BYPASS").as_deref()==Ok("'''+name+'''")) {
            return Err(LaserError::ContractViolation);
        }
    }'''
    pattern2 = r'(?m)^(    let st = unsafe \{ laser_(cp_\w+)\(.*;)$'
    def record(match):
        return match[1]+'''
    #[cfg(not(exact_core_no_std))]
    {
        static FIRST: std::sync::Once = std::sync::Once::new();
        FIRST.call_once(|| {
            if let Some(path)=std::env::var_os("CP_STYLES_TRACE") {
                use std::io::Write;
                let mut file=std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
                let row=format!("'''+match[2]+'''\\t{}\\t{}\\n",
                    std::env::current_exe().unwrap().display(),std::thread::current().name().unwrap_or(""));
                file.write_all(row.as_bytes()).unwrap();
            }
        });
    }'''
    return re.sub(pattern2,record,re.sub(pattern,insert,bindings))
