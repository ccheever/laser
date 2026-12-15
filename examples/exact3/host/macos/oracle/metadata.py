import shutil


def metadata(src, replace):
    shutil.copyfile('oracle/adapter/meta.rs', src/'meta.rs')
    replace(src/'lib.rs','        let clean: String = slug','        Self {','')
    p=src/'lib.rs'
    p.write_text(p.read_text().replace('format!("com.exact.{clean}")','crate::adapter::bundle_id(slug)'))
    replace(p,'        for (name, value) in [','\n    }','        crate::adapter::window(self)')
    replace(p,'        if self.name.trim().is_empty()', '\n    }','        crate::adapter::config(self)')
    replace(src/'workspace.rs', '        if self.panes.len()', '\n    }',
            '        crate::adapter::workspace(self.panes.len(), self.dividers.len(), self.identifiers().cloned().collect())')
    p=src/'plist.rs'
    p.write_text(p.read_text().split('fn render(config:')[0]+
                 'use crate::adapter::render_plist as render;\n'
                 'pub(crate) use crate::adapter::entitlement as capture_entitlements;\n')
    p=src/'build.rs'
    replace(p,'    format!("{:x}", Sha256::digest(bytes))','\n}', '    crate::adapter::sha(bytes)')
    replace(p,'    let mut flags = if release {','\n}', '    crate::adapter::swift_job(work,release,help)')
    p=src/'prebuilt.rs'
    replace(p,'    let mut input = fs::File::open(file)', '\n}', '''    let mut input = fs::File::open(file).map_err(|e| format!("read {}: {e}", file.display()))?;
    let mut bytes=Vec::new();
    std::io::Read::read_to_end(&mut input,&mut bytes).map_err(|e|e.to_string())?;
    Ok(crate::adapter::sha(&bytes))''')
    p.write_text(p.read_text().replace('format!("{:x}", Sha256::digest(inputs))','crate::adapter::sha(&inputs)'))
    p=src/'package.rs'
    p.write_text(p.read_text().replace('reply.id.trim().is_empty() || reply.status != "Accepted"',
                    '!crate::adapter::k::mac_accepted(reply.id.as_bytes(),reply.status.as_bytes()).unwrap()'))
    replace(p,'        match child.try_wait() {','\n    }\n}', '''        let result=child.try_wait();
        let reply=match &result {Ok(None)=>0,Ok(Some(s))=>if s.success(){1}else{2},Err(_)=>3};
        let ns=|d:Duration| u64::try_from(d.as_nanos()).unwrap_or(u64::MAX);
        match crate::adapter::k::mac_disk_job(reply,ns(start.elapsed()),ns(timeout)).unwrap() {
            1=>return Ok(()),
            2=>{
                let status=result.unwrap().unwrap();
                let detail=fs::read_to_string(log).unwrap_or_default();
                return Err(format!("hdiutil failed ({status}): {}",detail.trim()));
            }
            3=>std::thread::sleep(Duration::from_millis(100)),
            action=>{
                let _=child.kill();
                let _=child.wait();
                return Err(if action==5 {format!("wait for hdiutil: {}",result.unwrap_err())}
                    else {format!("hdiutil timed out after {} seconds. Check disk image services or omit --dmg",timeout.as_secs())});
            }
        }''')
    p=src/'publish.rs'
    replace(p,'                if !entry.file_type()', '\n                {',
            '''                if !crate::adapter::k::mac_pack_entry(entry.file_type().map_err(|e|e.to_string())?.is_file(),
                    entry.file_name().as_encoded_bytes()).unwrap()''')
    replace(p,'    for (index, (from, to, existed))','\n}',open('oracle/adapter/publication.rs').read())
