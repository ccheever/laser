"""Install the floor, marker and stage bridges in the scratch Unix workspace."""
from pathlib import Path
import shutil

def install_origin(base,replace):
    src=base/'src'
    shutil.copyfile(Path(__file__).with_name('driver.rs'),src/'xtc_origin.rs')
    with (src/'lib.rs').open('a') as f:
        f.write('\n#[cfg(unix)]\nmod xtc_origin;\n')
    file=src/'trust_publish_floor.rs'
    code=replace(file.read_text(),'merge_targets_floor','    crate::xtc_origin::targets(current,seq,sha)')
    file.write_text(replace(code,'merge_timestamp_floor','    crate::xtc_origin::merge(current,true,seq,sha)'))
    file=src/'trust_publish_origin.rs'
    code=file.read_text()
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
    file.write_text(code)
    file=src/'trust_publish_install.rs'
    code=replace(file.read_text(),'stage_files','        xtc_stage(self,origin_fd)')
    file.write_text(code+'\n'+Path(__file__).with_name('stage_driver.rs').read_text())
