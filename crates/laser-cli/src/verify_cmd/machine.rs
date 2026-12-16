//! @ref LLP 0046.003#revision — validate the module through native
//! selection. A source query has no executable to inspect.
mod portable;

use laser_emit_c::{EmitOptions, emit_assembly};
use laser_syntax::compact::lower_with_asm;

fn report(file: &str, name: &str, json: bool, proof: bool) -> Result<String, String> {
    let input = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
    let (beam, variants) = lower_with_asm(&input)?;
    let module = laser_ir::elaborate_k("inspect", &beam, &[], None).0;
    if module.has_errors() {
        return Err(module
            .diagnostics
            .iter()
            .map(|d| format!("{} {}", d.code, d.message))
            .collect::<Vec<_>>()
            .join("\n"));
    }
    let variant = variants
        .iter()
        .find(|v| v.function() == name && v.fixed().is_some())
        .ok_or("no fixed machine implementation for that function")?;
    let leaf = variant.fixed().unwrap();
    // Check both modes, including their different generated symbol sets.
    for check in [true, false] {
        emit_assembly(&module, &variants, "arm64", check, EmitOptions::default())?;
    }
    let read = leaf.read_bytes();
    let packet = if proof {
        let f = module
            .functions
            .iter()
            .find(|f| f.name == name)
            .ok_or("no typed body for proof input")?;
        portable::packet(f, read)?
    } else {
        String::new()
    };
    let kind = if read > 0 { "base" } else { "u64" };
    let inputs = leaf
        .input_registers()
        .iter()
        .map(|r| format!("x{r}:{kind}"))
        .collect::<Vec<_>>();
    let output = leaf.output_register();
    let inline = leaf.inline_requested();
    let code = leaf
        .code()
        .iter()
        .map(|(text, word)| {
            if json {
                // Machine spelling is constructed from ASCII register numbers and a
                // closed grammar. Function names are restricted to K identifiers.
                format!(r#"{{"instruction":"{text}","expected_word":"0x{word:08x}"}}"#)
            } else {
                format!("0x{word:08x}  {text}")
            }
        })
        .collect::<Vec<_>>();
    let bytes = leaf.code().len() * 4;
    let writes = leaf.writes().iter().collect::<Vec<_>>();
    let scope = if leaf.block() { "block" } else { "leaf" };
    let pinned = leaf.pinned();
    let reads_flags = leaf.reads_flags();
    let writes_flags = leaf.writes_flags();
    let digest = laser_sunfish::blake3_hex(input.as_bytes());
    if json {
        Ok(format!(
            r#"{{"function":"{name}","source_blake3":"{digest}","target":"arm64","evidence":"source","selection":"explicit_only","equivalence":"unverified","linked":false,"bridge_bytes":null,"scope":"{scope}","expected_code_bytes":{bytes},"inputs":{inputs:?},"output":"x{output}:u64","inline_requested":{inline},"register_writes":{writes:?},"reads_nzcv":{reads_flags},"writes_nzcv":{writes_flags},"read_bytes":{read},"write_bytes":0,"stack_bytes":0,"pinned":{pinned},"code":[{}]{packet}}}"#,
            code.join(",")
        ))
    } else {
        Ok(format!(
            "{name} arm64 {scope}, source only, unverified, bridge excluded\n{inputs:?} -> x{output}:u64, inline requested {inline}, writes {writes:?}, NZCV read {reads_flags} written {writes_flags}, reads {read} bytes, expected {bytes} code bytes, pinned {pinned}\n{}",
            code.join("\n")
        ))
    }
}

pub(super) fn query(args: &[String], json: bool) -> i32 {
    let proof = args.iter().any(|a| a == "--proof-input");
    let args = args
        .iter()
        .filter(|s| !matches!(s.as_str(), "--json" | "--proof-input"))
        .map(String::as_str)
        .collect::<Vec<_>>();
    let [file, name] = args.as_slice() else {
        eprintln!("usage: laser query machine <file.lsrk> <function> [--json] [--proof-input]");
        return 2;
    };
    if !file.ends_with(".lsrk") || file.starts_with('-') || name.starts_with('-') {
        eprintln!("expected a .lsrk path and function name");
        return 2;
    }
    match report(file, name, json || proof, proof) {
        Ok(s) => {
            println!("{s}");
            0
        }
        Err(e) => {
            eprintln!("{e}");
            1
        }
    }
}
