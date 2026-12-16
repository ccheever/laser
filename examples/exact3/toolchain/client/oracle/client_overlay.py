"""Replace update, cache and trust comparisons in the disposable Cargo workspace."""
from pathlib import Path
import shutil

def install_client(base,replace):
    src=base/'src'
    shutil.copyfile(Path(__file__).with_name('driver.rs'),src/'xtc_client.rs')
    with (src/'lib.rs').open('a') as f:
        f.write('\n#[cfg(unix)]\nmod xtc_client;\n')
    file=src/'trust_bridge.rs'
    code=replace(file.read_text(),'verify_head_against_targets','    crate::xtc_client::head(head,targets)')
    i=code.index('    let mut config: Value =')
    j=code.index('    let exact = open_exact',i)
    code=code[:i]+'    let (migrated, app_row) = crate::xtc_client::enrollment(&original)?;\n'+code[j:]
    i=code.index('        config["toolchainTrustMigrated"]')
    j=code.index('        let stage = Stage::new',i)
    code=code[:i]+'        let stamped = crate::xtc_client::stamp(&original, &app_row)?;\n'+code[j:]
    file.write_text(code.replace('use serde_json::Value;','').replace('io, pin_from, refuse','io, refuse'))
    file=src/'update.rs'
    code=replace(file.read_text(),'text','        crate::xtc_client::text(self)')
    code=replace(code,'matches','''        match crate::xtc_client::receipt(self.sequence,&self.head_sha256,self.signed_at,receipt){
            0=>Ok(false),1=>Ok(true),2=>Err(invalid_receipt()),3=>Err(stale(self.sequence)),_=>unreachable!(),
        }''')
    start=code.index('    if current && previous != head.core_sha256')
    end=code.index('    let mut result = Update',start)
    code=code[:start]+'''    let (head_age_seconds,head_future_seconds,head_age_warning)=
        crate::xtc_client::age(now,head.signed_at,current,&previous,&head.core_sha256).ok_or_else(|| stale(head.sequence))?;
'''+code[end:]
    code=code.replace('head_future_seconds: head.signed_at.saturating_sub(now),','head_future_seconds,').replace('head_age_warning: head_age_seconds > HEAD_WARNING_SECONDS,','head_age_warning,')
    file.write_text(code)
    file=src/'cache_update.rs'
    code=replace(file.read_text(),'confirm','        self.xtc_confirm()')
    code=replace(code,'commit','        self.committed=true; self.xtc_drain(true);')
    code=replace(code,'drop','        self.xtc_drain(false);')
    file.write_text(code+'\n'+Path(__file__).with_name('cache_driver.rs').read_text())
    file=src/'trust_state.rs'
    code=replace(file.read_text(),'decode_state','    crate::xtc_client::decode(bytes)')
    code=replace(code,'load_state','    crate::xtc_client::load(|path,limit,code|read_confined_optional(app,path,limit,code))')
    code=code[:code.index('#[derive(Serialize')]+code[code.index('/// Reads the saved'):]
    file.write_text(replace(code,'encode_state','    crate::xtc_client::encode(state)'))
    file=src/'app_exchange.rs'
    code=replace(file.read_text(),'finish','        self.xtc_finish(app,commit)')
    begin=code.index('    fn restore<')
    end=code.index('    /// Putting the displaced file',begin)
    file.write_text(code[:begin]+code[end:]+'\n'+Path(__file__).with_name('exchange_driver.rs').read_text())
