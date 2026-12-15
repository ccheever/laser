from pathlib import Path
import shutil

def install_catalog(base,replace):
    src=base/'src'
    shutil.copyfile(Path(__file__).with_name('driver.rs'),src/'xtc_catalog.rs')
    with (src/'lib.rs').open('a') as f:
        f.write('\n#[cfg(unix)]\nmod xtc_catalog;\n')
    file=src/'catalog.rs'
    code=replace(file.read_text(),'check_validity','    crate::xtc_catalog::validity(issued_at,expires_at,root.max_targets_validity,now)')
    code=replace(code,'sign_envelope',"""
    let mut ids = Vec::with_capacity(keys.len());
    for key in keys {
        let bytes: [u8; 32] = key.public_key().as_ref().try_into()
            .map_err(|_| refuse("toolchain.key-unavailable", "invalid Ed25519 public key"))?;
        ids.push(key_id(&bytes));
    }
    let (count, ranks) = crate::xtc_catalog::key_ranks(&ids, false);
    let mut sorted: Vec<Option<SignatureEntry>> = (0..count).map(|_| None).collect();
    for ((key, id), rank) in keys.iter().zip(ids).zip(ranks) {
        if rank == 0 { continue; }
        let sig = key.sign(payload.as_bytes());
        let signature = sig.as_ref().try_into()
            .map_err(|_| refuse("toolchain.key-unavailable", "invalid Ed25519 signature"))?;
        sorted[rank as usize - 1] = Some(SignatureEntry { key_id: id, signature });
    }
    let sigs: Vec<_> = sorted.into_iter().map(Option::unwrap).collect();
    Ok(encode_envelope(payload, &sigs).into_bytes())""")
    code=replace(code,'parse_u64_strict','    crate::xtc_catalog::number(raw,label)')
    code=replace(code,'decode_sha256','    crate::xtc_catalog::digest(raw,label)')
    code=replace(code,'text','        crate::xtc_catalog::text(self)')
    a=code.index('    let mut statuses = vec!')
    b=code.index('    for (idx, head)',a)
    code=code[:a]+'    let statuses=crate::xtc_catalog::statuses(heads);\n'+code[b:]
    a=code.index('        let expected_seq = idx as u64 + 1;')
    b=code.index('        let parts = parsed',a)
    code=code[:a]+'        let parsed=crate::xtc_catalog::checked(idx,head,&mut record_of)?;\n'+code[b:]
    i=code.index('    let pages_fetched = pages.len();')
    j=code.index('\n}',i)
    code=code[:i]+'''    Ok(crate::xtc_catalog::verified(
        &pages,verified_root.root.version,outcome.targets.sequence,signature_hex(&targets_sha256),
    ))'''+code[j:]
    file.write_text(code)
    code=replace(file.read_text(),'load_readonly_trust_anchor','    xtc_anchor(anchor,now)')
    file.write_text(code+'\n#[cfg(unix)]\n'+Path(__file__).with_name('anchor_driver.rs').read_text())
