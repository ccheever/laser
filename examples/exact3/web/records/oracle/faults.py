# Keep each independently observable fault in a single batch as well as running kmutate.
faults = [
 ('c=47','c=48','limits'),
 ('if text[i]==10:', 'if text[i]==11:', 'lines'),
 ('WEB_RECORDS_REGION_FALLBACK: u32=1','WEB_RECORDS_REGION_FALLBACK: u32=8','diagnostic'),
 ('No site is published.', 'No site is publishEd.', 'diagnostic'),
 ('\"usage\\",\\"exit_code','\"usagg\\",\\"exit_code','usage'),
 ('pointer=as_u32(split)','pointer=0','compiler'),
 ('No build record was read.', 'No build record was Read.', 'refusal'),
]
faults += [
    ('if v.bits!=1:', 'if v.bits!=2:', 'why'),
    ('if steps!=1:', 'if steps!=2:', 'receipt'),
    ('if app_mode==1 and','if app_mode==0 and','receipt'),
    ('-build-', '-buiLd-', 'sidecar'),
    ('if kind==0 and not dg_utf(data):','if kind==0 and dg_utf(data):','inputs'),
    ('if had_wasm!=has_wasm','if had_wasm==has_wasm','inputs'),
    ('if urls.len!=0:', 'if urls.len==0:', 'inputs'),
    ('if line==0 or not dg_utf(text):', 'if line!=0 or not dg_utf(text):','binding'),
    ('if display:', 'if not display:', 'path'),
    ('b".forma"', 'b".formb"', 'consult'),
]
faults += [
    ('bit==166', 'bit==165','css'),
    ('JSON.stringify({', 'JSAN.stringify({','expression'),
    ('component_default','component_DEFAULT','origin'),
    ('if session:', 'if not session:', 'site'),
    ('is outside the app directory', 'is Outside the app directory','input_error'),
    ('if timed:', 'if not timed:', 'stage_bounds'),
]
faults += [
    ('c.serial!=r.serial', 'c.serial==r.serial','effects'),
    ('as_u32(unit_info)-1,at: j','as_u32(unit_info)+1,at: j','leaves'),
]
faults += [
    ('index+=1\n\treturn -1\n\n@export_abi\npub fn web_records_source_message','index+=2\n\treturn -1\n\n@export_abi\npub fn web_records_source_message','sources'),
]
faults += [
    ('if diff<0: break','if diff>0: break','fields_prior'),
    ('Choose a fresh output in a writable directory','Choose a fresh output in a writeable directory','fields_write'),
]
