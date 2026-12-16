"""Install the floor, marker and stage bridges in the scratch Unix workspace."""
from pathlib import Path
import shutil

def install_origin(base,replace):
    src=base/'src'
    shutil.copyfile(Path(__file__).with_name('driver.rs'),src/'xtc_origin.rs')
    with (src/'lib.rs').open('a') as f:
        f.write('\n#[cfg(unix)]\nmod xtc_origin;\n')
    shutil.copyfile(Path(__file__).with_name('guard_driver.rs'),src/'xtc_guard.rs')
    with (src/'lib.rs').open('a') as f:
        f.write('\n#[cfg(unix)]\nmod xtc_guard;\n')
    file=src/'trust_publish_floor.rs'
    code=replace(file.read_text(),'merge_targets_floor','    crate::xtc_origin::targets(current,seq,sha)')
    code=replace(code,'merge_timestamp_floor','    crate::xtc_origin::merge(current,true,seq,sha)')
    code=replace(code,'check_signer_root_header','    crate::xtc_guard::signer(active_root,chain_root_at_sf,false,&mut None,&mut None,&mut 0,Some(sf),0)')
    code=replace(code,'enforce_signer_floor','    crate::xtc_guard::signer(active_root,chain_root_at_sf,migrated,targets_floor,timestamp_floor,time_floor,signer_floor,1+u32::from(allow_behind_signer))')
    code=replace(code,'enforce_timestamp_within_checkpoint','    crate::xtc_guard::bound(ts,ts_hash,cp,label)')
    code=replace(code,'trust_dir_has_artifacts_inner','    super::xtc_scan(trust_fd,1+u32::from(include_stages),0).map(|v|v.1)')
    file.write_text(replace(code,'cleanup_stale_stage_files','    super::xtc_scan(trust_fd,3,active_root_version).map(drop)'))
    file=src/'trust_publish_origin.rs'
    code=replace(file.read_text(),'root_digest',
        '        crate::xtc_origin::root_digest(&self.root_digests,self.root_exists,self.prev_root.is_some(),version)')
    for kind,name in enumerate(['active_marker_name','prev_targets_name','ts_targets_name']):
        code=replace(code,name,f'    crate::xtc_origin::marker({kind},root_version)')
    start=code.index('let next_timestamp_seq = if sf.timestamp_seq_floor')
    end=code.index('});',code.index('return Ok(OriginFloorState',start))+3
    code=code[:start]+'return crate::xtc_origin::clock(head_sequence,now,Some(sf.timestamp_seq_floor),sf.time_floor,false);'+code[end:]
    start=code.index('return Ok(OriginFloorState {',start)
    end=code.index('});',start)+3
    code=code[:start]+'return crate::xtc_origin::clock(head_sequence,now,None,0,false);'+code[end:]
    start=code.index('let effective_now = now.max(floor.time_floor);',start)
    end=code.index('\n}',start)
    code=code[:start]+'crate::xtc_origin::clock(head_sequence,now,max_seq,floor.time_floor,true)'+code[end:]
    code=replace(code,'list_origin_root_versions','    xtc_scan(trust_fd,0,0).map(|v|v.0)')
    file.write_text(code+'\n'+Path(__file__).with_name('scan_driver.rs').read_text())
    file=src/'trust_publish_install.rs'
    code=replace(file.read_text(),'stage_files','        xtc_stage(self,origin_fd)')
    code=replace(code,'preserve_for_forward_recovery','        self.xtc_preserve(cause,failed_targets,failed_timestamp,root_exposed)')
    for name,args in [('rename_stage_and_sync','u32::from(is_timestamp),None,dest'),
                      ('finish_install','2,Some(origin_fd),TRUST_SUBDIR')]:
        call='self.xtc_end('+args+',root_exposed,sync_fn,'
        code=replace(code,name,'        #[cfg(test)]\n        return '+call+'true,|op,name|on_op(xtc_observe(op),name));\n'
            +'        #[cfg(not(test))]\n        return '+call+'false,|_,_|unreachable!());')
    code=replace(code,'drop','        self.xtc_end(3,None,"",false,&mut |_,_|unreachable!(),false,|_,_|unreachable!()).unwrap();')
    file.write_text(code+'\n'+Path(__file__).with_name('stage_driver.rs').read_text()+'\n'+Path(__file__).with_name('finish_driver.rs').read_text())
