        if !output.status.success(){
            return Err(cargo_failure(&output.stderr)?);
        }
        for line in String::from_utf8_lossy(&output.stdout).lines(){
            let n=line.len();
            let cap=crate::extent(n,4,4)?;
            let mut dst=vec![0;n];
            let pos=ffi::ec_artifact(line.as_bytes(),&mut vec![0;n],&mut vec![0;cap],&mut dst).unwrap();
            if pos!=u32::MAX{
                dst.truncate(pos as _);
                return Ok(PathBuf::from(String::from_utf8(dst).unwrap()))
            }
        }
        Err("Cargo did not report the exact-carrier executable".into())
    })
}

fn cargo_failure(stderr: &[u8]) -> Result<String,String> {
    let text=String::from_utf8_lossy(stderr);
    let mut dst=vec![0;crate::extent(text.len(),1,64)?];
    let n=ffi::ec_stderr(text.as_bytes(),&mut dst).unwrap();
    dst.truncate(n as usize);
    Ok(String::from_utf8(dst).unwrap())
}

#[test]
fn cargo_refusal_and_metadata() {
    let lines=(0..23).map(|i|format!("line {i}")).collect::<Vec<_>>();
    let stderr=lines.join("\r\n")+"\r\n";
    assert_eq!(cargo_failure(stderr.as_bytes()).unwrap(), format!("the data crate did not build:\n{}",lines[3..].join("\n")));
    assert_eq!(package("[package]\nname = \"\"\n"),Some(String::new()));
    assert_eq!(package("[package]\n"),None);
    assert_eq!(manifest_path_deps(r#"target = { "cfg(unix)" = { dependencies = { a = { path = "p" } } } }"#).unwrap(),vec![PathBuf::from("p")]);
}
