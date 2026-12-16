//! @ref LLP 0046.003#revision — validate the module through native
//! selection. A source query has no executable to inspect.

use laser_emit_c::{EmitOptions, emit_assembly};
use laser_syntax::compact::lower_selection;

fn report(file: &str, name: &str, json: bool, proof: bool) -> Result<String, String> {
    let input = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
    let (beam, variants) = lower_selection(&input)?;
    let module = laser_ir::elaborate_k("inspect", &beam, &[], None).0;
    if module.has_errors() {
        return Err(module
            .diagnostics
            .iter()
            .map(|d| format!("{} {}", d.code, d.message))
            .collect::<Vec<_>>()
            .join("\n"));
    }
    let certificates = module
        .functions
        .iter()
        .any(|f| f.certify != laser_ir::CertifySet::default());
    let has_reverse = variants.iter().any(|v| v.reverse().is_some());
    if let Some(reverse) = variants
        .iter()
        .find(|v| v.function() == name)
        .and_then(|v| v.reverse())
    {
        // @ref LLP 0046.041#revision — printing a closed loop requires
        // the same comparison as selection and creates no proof packet.
        if proof {
            return Err("for reverse, use build --prove-asm to retain selection.lean".into());
        }
        laser_emit_c::inspect_selection(&module, &variants)?;
        let requested = module
            .functions
            .iter()
            .filter(|f| f.certify.no_alloc)
            .map(|f| f.name.as_str())
            .collect::<Vec<_>>();
        let digest = laser_sunfish::blake3_hex(input.as_bytes());
        let count = reverse.count_reg();
        let indexed=reverse.source().map(|c| if json {
            format!(r#""descriptor":"x{}","indexed_column":{c},"indexed_base":"x{}","capacity":"w{}","#,count-1,count+1,count+2)
        } else {
            format!(", descriptor x{}, source column {c} at x{}, row capacity w{}",count-1,count+1,count+2)
        }).unwrap_or_default();
        let words = reverse
            .words()
            .iter()
            .map(|w| format!("0x{w:08x}"))
            .collect::<Vec<_>>();
        let edits = reverse.edits();
        let lanes = reverse.lanes();
        return Ok(if json {
            format!(
                r#"{{"function":"{name}","target":"arm64","kind":"reverse","source_blake3":"{digest}","unchecked_no_alloc":{requested:?},"count":"x{count}","edit":{edits:?},{indexed}"state_words":{lanes},"words":{words:?},"evidence":"symbolic_step","linked":false,"proved":false}}"#
            )
        } else {
            format!(
                "{name} arm64 reverse, end cursors x0..x{}, edit {edits:?}{indexed}, u64 count x{count}, state v0..v{}\nsymbolic step checked, no proof or link check, unchecked no_alloc requests {requested:?}\n{}",
                edits.len() - 1,
                lanes / 2 - 1,
                words.join(" ")
            )
        });
    }
    let variant = variants
        .iter()
        .find(|v| v.function() == name && v.fixed().is_some())
        .ok_or("no fixed machine implementation for that function")?;
    let leaf = variant.fixed().unwrap();
    // @ref LLP 0046.030#revision — retain requests and the original
    // source identity. Source inspection cannot discharge a certificate.
    let mut requested = Vec::new();
    if certificates || has_reverse {
        laser_emit_c::inspect_selection(&module, &variants)?;
        for f in &module.functions {
            if f.certify.no_alloc {
                requested.push(f.name.as_str());
            }
        }
    } else {
        // Check both ordinary modes including their generated symbol sets.
        for check in [true, false] {
            emit_assembly(&module, &variants, "arm64", check, EmitOptions::default())?;
        }
    }
    let read = leaf.read_bytes();
    let f = module
        .functions
        .iter()
        .find(|f| f.name == name)
        .ok_or("no typed body for machine query")?;
    let row = match f.ret_ty {
        laser_ir::Ty::Record(id) => Some(
            laser_ir::RecordDef::resolved(&module.records, id)
                .ok_or("unresolved machine result")?,
        ),
        _ => None,
    };
    let packet = if proof {
        laser_emit_c::machine_packet(f, leaf, row)?
    } else {
        String::new()
    };
    let inputs = leaf
        .input_registers()
        .iter()
        .zip(leaf.layout())
        .map(|(r, p)| {
            let kind = if p.unit == 0 { "u64" } else { "base" };
            format!("{r}:{kind}")
        })
        .collect::<Vec<_>>();
    let output = if let Some(row) = row {
        let fields = row
            .fields
            .iter()
            .enumerate()
            .map(|(i, field)| {
                let name = &field.name;
                let r = leaf
                    .field_register(i, name)
                    .ok_or("missing machine result")?;
                Ok(if json {
                    format!(r#"{{"field":"{name}","register":"{r}","type":"u64"}}"#)
                } else {
                    format!("{name}={r}:u64")
                })
            })
            .collect::<Result<Vec<_>, &str>>()?
            .join(", ");
        let ty = &row.name;
        if json {
            format!(r#""record":"{ty}","outputs":[{fields}]"#)
        } else {
            format!("{ty}({fields})")
        }
    } else {
        let r = leaf.output_registers()[0];
        if json {
            format!(r#""output":"{r}:u64""#)
        } else {
            format!("{r}:u64")
        }
    };
    let write_size = leaf
        .stores()
        .map_or(0, |_| 8 * leaf.output_registers().len());
    let stores=leaf.stores().map(|s|if json{
        format!(r#","result_base":"x{}","result_stores":{},"store_target":"result_or_comparison_scratch","exclusive_result":"caller_obligation""#,s.base,s.count)
    }else{
        format!(", {} stores via x{} write {write_size} bytes to exclusive result (caller obligation) or comparison scratch",s.count,s.base)
    }).unwrap_or_default();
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
    let certs = if requested.is_empty() {
        String::new()
    } else if json {
        format!(r#","unchecked_no_alloc":{requested:?}"#)
    } else {
        format!("\nUnchecked no_alloc requests {requested:?}")
    };
    let unit_text = if read > 0 && inputs.len() > 1 {
        crate::prove_asm::describe_views(leaf.layout(), leaf.input_registers(), None, json)
    } else {
        let unit = leaf.layout()[0].unit;
        let elements = leaf.layout()[0].elements();
        if json {
            format!(r#","element_bytes":{unit},"prefix_elements":{elements}"#)
        } else if read == 0 {
            String::new()
        } else {
            format!(" ({elements} elements of {unit} bytes)")
        }
    };
    if json {
        Ok(format!(
            r#"{{"function":"{name}","source_blake3":"{digest}","target":"arm64","evidence":"source","selection":"explicit_only","equivalence":"unverified","linked":false,"bridge_bytes":null,"scope":"{scope}","expected_code_bytes":{bytes},"inputs":{inputs:?},{output}{stores},"inline_requested":{inline},"register_writes":{writes:?},"reads_nzcv":{reads_flags},"writes_nzcv":{writes_flags},"read_bytes":{read}{unit_text},"write_bytes":{write_size},"stack_bytes":0,"pinned":{pinned}{certs},"code":[{}]{packet}}}"#,
            code.join(",")
        ))
    } else {
        Ok(format!(
            "{name} arm64 {scope}, source only, unverified, bridge excluded\n{inputs:?} -> {output}{stores}, inline requested {inline}, writes {writes:?}, NZCV read {reads_flags} written {writes_flags}, reads {read} bytes{unit_text}, expected {bytes} code bytes, pinned {pinned}{certs}\n{}",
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
