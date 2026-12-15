fn main() -> Result<(), String> {
    if let Some(message) = gate() {return Err(message)}
    let mut buffer = [0; 128];
    let mut args = None;
    let mut arg = String::new();
    let mut status = 0;
    let mut request = 0;
    let mut shaders = None;
    let mut error = None;
    loop {
        let step = gn::gn_editor(request, status, arg.as_bytes(), &mut buffer).unwrap();
        let text = std::str::from_utf8(&buffer[..(step >> 8) as usize]).unwrap();
        request = step & 255;
        match request {
            1 => status = match bundle::beside(text) {
                Ok(data) => { shaders = data; u32::from(shaders.is_some()) }
                Err(e) => { error = Some(e); 2 }
            },
            2 => status = match args.get_or_insert_with(std::env::args).next() {
                Some(a) => { arg = a; 1 }
                None => 0,
            },
            3 | 4 => return window::run(shaders.unwrap(), request == 4),
            5 => return Err(error.unwrap()),
            6 => return Err(text.into()),
            _ => unreachable!(),
        }
    }
}
