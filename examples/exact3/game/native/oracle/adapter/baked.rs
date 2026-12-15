            2 => {
                reply = match bundle::beside(std::str::from_utf8(&name).unwrap()) {
                    Ok(None) => 0,
                    Ok(Some(bytes)) => { bundle_bytes = Some(bytes); 1 }
                    Err(error) => { failure = Some(error); 2 }
                };
            }
            // ADMIT
            4 => start = Some(start.take().unwrap().shaders(bundle_bytes.take().unwrap())),
            6 => {
                eprintln!("{}", failure.take().unwrap());
                return std::process::ExitCode::FAILURE;
            }
