"""Run independent single-edit mutants in one compilation.

For each mutation clone only the edited definition and callers on the
path to one existing vector. The rest of the program is unmodified and
shared. A compile error or an unexpected trap does not kill a mutant.
"""
import os, re, subprocess
from pathlib import Path

# The two checked arithmetic mutants have a specified overflow result.
# All others must return false on each of the three arms.
cases = [
    ("K1","ledger_seed","ga_ledger_equal","0..<3","0..<2"),
    ("K6","silence_edge","ga_facts","peak>ga_silent","peak>=ga_silent"),
    ('M1_tie','decimal_ties','ga_places','(rest==half and (n&1)!=0)','rest==half'),
    ('M4_fcut','filter_ceiling','ga_filter_refusal','1000000.0','1000001.0'),
    ('high_cutoff','filter_ceiling','ga_filter_refusal','high, hi: 1000000.0','high, hi: 1000001.0'),
    ('N1_ledger_clear','ledger_clear_overflow','ga_ledger_clear','state[1]=0','state[0]=0'),
    ('wide_request','wide_ring','ga_ring_request','1152921504606846975','2147483647'),
    ('wide_loan','wide_ring','ga_ring_loan','span[0]=head*2','span[0]=head'),
    ('wide_read','wide_ring','ga_ring_read','n>end','n>=end'),
    ('narrow_limit','ring_loans','ga_ring_push','cap>GA_RING_CHUNK','cap>=GA_RING_CHUNK'),
    ('debug_tag','debug_layout','ga_debug_leaf','Unsigned(','UnSigned('),
    ('negative_zero','dc_zero','ga_facts','f64_from_bits(0x8000000000000000)','0.0'),
    ('window','crossing_window','ga_crossings','if n==0: return -1.0','if n==0: return 0.0'),
    ('release_counts','rate_floors','ga_profile','if not debug:', 'if debug:'),
    ('audit_A','release_boundaries','ga_envelope','t>=fade','t>fade'),
    ('audit_B','stereo_edges','ga_between','x+(y-x)*fraction','y+(x-y)*fraction'),
    ('audit_C','source_reasons','ga_source_refusal','a[p+2]==1 and (a[p+5]&1)','a[p+2]==0 and (a[p+5]&1)'),
    ('audit_D','level_thresholds','ga_levels','6..<10','6..<9'),
    ('audit_E','pan_threshold','ga_spatial','0.000001','0.00001'),
    ('audit_F','wrap_position','ga_frame','f.position+%ga_step','f.position+ga_step'),
    ('audit_G','level_thresholds','ga_meter','a>ga_one','a>=ga_one'),
    ('audit_H','level_thresholds','ga_levels','<ga_silent','<=ga_silent'),
    ('audit_I','signal_states','ga_frame','8388608.0','8388607.0'),
    ('audit_J','impact_0','ga_synthesize','0.45','0.46'),
    ('audit_K','nan_seam','ga_facts',' or seam!=seam',''),
    ('audit_M','pan_threshold','ga_distance_gain','seed==57','seed!=57'),
    ('audit_N','rate_floors','ga_mixer','m[0]/1000, b: 1','m[0]/1000, b: 2'),
    ('audit_O','release_boundaries','ga_release','length<left','length<=left'),
    ('audit_P','release_boundaries','ga_envelope','b: length/2','b: length/3'),
    ('audit_Q','signal_states','ga_frame','t>=ga_half','t>ga_half'),
    ('audit_T','segment_edges','ga_frames_into','ga_sub(a: at, b: seg.start)','at-seg.start'),
    ('audit_U','signal_states','ga_filter','y=state.high','state.high=y'),
    ('audit_V','ramp_sources','ga_execute','m[b+3]=m[b+2]','m[b+3]=m[b+1]'),
    ('audit_W','ramp_sources','ga_ramp','m[s+42]=m[s+40]','m[s+42]=m[s+39]'),
    ('audit_X','rms_tie','ga_facts','if r>rms','if r>=rms'),
    ('audit_Y','stereo_edges','ga_frame','a.base+i*stride','a.base+i*2'),
    ('audit_Z','wrap_position','ga_frame','next: next or voice','next: next'),

    ('mode_count','modal_storage','ga_mode_bank','(material<<8)|i','(material<<8)|4'),
    ('prestart_fraction','track_before_start','gc_sampling_exact_track_fraction','return f64_to_f32(0.0)','return f64_to_f32(1.0)'),
    ('undo_extent','command_storage','ga_stream_room','(request[0]+as_u64(count))*2','request[0]*2'),
    ('query_order','query_storage','ga_query_next','s[1]==2','s[1]!=2'),
    ('scan_lost','query_storage','ga_mark','s[6]==s[10]','s[6]!=s[10]'),
    ('shot_once','shot_storage','ga_shot_end','row[31]=1','row[31]=0'),
    ('render_publish','mixer_storage','ga_render_finish','header[4]=m[33]','header[4]=m[12]'),
    ('error_payload','error_storage','ga_refused','dst[2]=args[5]','dst[2]=args[4]'),
    ('pcm_loan','bank_storage','ga_register','params[5]!=samples','params[5]==samples'),
    ('wire_clear','wire_storage','ga_wire_rows','h[4]=0','h[4]=1'),
    ('modal_limit','modal_storage','ga_impact','b: 96000','b: 95000'),
    ('finding_spans','findings_storage','ga_findings','spans[2*i]=used','spans[2*i]=0'),
    ('ledger_loan','ledger_storage','ga_ledger_apply','rows.len/5','rows.len/6'),
    ('ring_storage','ring_storage','ga_ring_bind','available<need','available<=need'),
    ('retention','ring_0','ga_ring_push','if n<cap: n+=1','if n<cap: n+=0'),
    ('wrap','ring_0','ga_ring_read','(back+as_u64(i)+1)','(back+as_u64(i)+0)'),
    ('clear','ring_0','ga_ring_clear','ring[2]=0','ring[2]=1'),
    ('stereo','ring_0','ga_ring_push','src[i*2+1]','src[i*2]'),
    ('zero_divisor','domains','ga_div32','valid: 0','valid: 1'),
    ('zero_ceil','domains','ga_ceil64','valid: 0','valid: 1'),
    ('slot_index','domains','ga_slot','return GD_NONE','return 0'),
    ('bus_index','domains','ga_bus','return GD_NONE','return 0'),
    ('clock','math','ga_div32','((hi%d)<<32)','((hi%1)<<32)'),
    ('ceiling','math','ga_ceil64','if rem==0:', 'if rem!=0:'),
    ('ratio','math','ga_fixed','65536.0','65535.0'),
    ('name','math','ga_named','return gd_fnv1a(name)','return 0'),
    ('order','ledger','ga_ledger_push','if ga_before(','if not ga_before('),
    ('snapshot','ledger','ga_ledger_equal','last_a.len!=last_b.len: return false','last_a.len!=last_b.len: return true'),
    ('undo','retry','ga_retry','state[8]!=32','state[8]==32'),
    ('sequence','retry','ga_retry','state[4]=first','state[4]=first+1'),
    ('message','receipt','ga_sentence','the command at sequence','the command of sequence'),
    ('nested','receipt','ga_receipt','and code==457','and code==458'),
    ('clip','facts','ga_check','f[7]>0','f[7]>3'),
    ('seam','facts','ga_facts','dst[10]=ga_bits(seam)','dst[10]=0'),
    ('diagnostics','facts','ga_finding','dc offset','dc OFFSET'),
    ('resonance','impact_0','ga_mode','310.0','311.0'),
    ('normalize','impact_4','ga_synthesize','0.85','0.84'),
    ('crossing','impact_1','ga_crossings','0.5','0.4'),
    ('version','plain','ga_wire_head','version!=1','version!=2'),
    ('history','plain','ga_push','w[2]!=8','w[2]!=7'),
    ('oscillator','plain','ga_frame','gm_sin(ga_tau*t)','gm_sin(t)'),
    ('filter','heard','ga_frames_into','m[2]==0 and (a.low','m[2]!=0 and (a.low'),
    ('bus','plain','ga_sum','bus[p]=bus[p]+x','bus[p]=bus[p]-x'),
    ('delivery','delivery','ga_delivery','row[8]=ordinal','row[8]=ordinal+1'),
    ('truncated_cue','delivery','ga_delivery','return 479','return 1'),
    ('defaults','builder','ga_builder','if op==1: row[10]=word','if op==1: row[10]=0'),
    ('drop','builder','ga_publish','return not panicking','return panicking'),
    ('rolloff','distance','ga_distance_gain','let far=gm_max','let far=gm_min'),
    ('linear','distance','ga_distance_gain','if seed==58','if seed==0'),
    ('exponent','distance','ga_falloff','power< -126.0','power< -1.0'),
    ('trailing','malformed','ga_wire_rows','seed!=10','seed!=0'),
    ('offset','malformed','ga_wire_command','r.fault!=17','r.fault!=0'),
    ('bad_tag','malformed','ga_wire_command','tag>8','tag>11'),
    ('plain_bank','bank','ga_bank_read','return 486','return 472'),
    ('pcm','bank','ga_bank_emit','kind: 3, bits: a[p+3]','kind: 3, bits: a[p+2]'),
    ('largest','wire_windows','ga_wire_read','src.len-r.pos<GA_LARGEST','src.len-r.pos<GA_LARGEST-1'),
    ('window_floor','wire_windows','ga_wire_begin','if window<GA_LARGEST','if window<GA_CMD'),
    ('row_clear','wire_windows','ga_wire_read','w[k*GA_CMD+j]=0','w[k*GA_CMD]=0'),
    ('fields','bank_window_skip','ga_bank_step','src.len-r.pos<GA_FIELDS','src.len-r.pos<GA_ROW'),
    ('skip','bank_window_skip','ga_bank_step','next=base+as_u64(r.pos)+size','next=base+size'),
    ('long_name','bank_windows','ga_bank_label','st[27]=base\n','st[27]=base+1\n'),
    ('copy_room','bank_window_writes','ga_bank_request','st[3]=st[19]+64','st[3]=st[19]+63'),
    ('shift','admission','ga_shift','if end<=m[11]','if end<m[11]'),
    ('queue','admission','ga_count','return m[15]-m[16]','return m[15]+1'),
    ('bad_rate','admission','ga_push','return 451','return 452'),
    ('zero_hz','admission','ga_push','return 452','return 453'),
    ('old','admission','ga_push','return 454','return 455'),
    ('changed','admission','ga_push','return 455','return 456'),
    ('missing','admission','ga_push','return 456','return 453'),
    ('no_history','admission','ga_reserve','return 466','return 467'),
    ('render_size','admission','ga_reserve','return 469','return 470'),
    ('digest','plain','ga_digest','final_rounds: 3','final_rounds: 2'),
]

def run():
    s=Path(os.environ['S'])
    source=(s/'suite.lsrk').read_text()
    pattern=r'^(?:pub )?fn (\w+)\(.*?(?=^\S|\Z)'
    defs={m[1]:m[0] for m in re.finditer(pattern,source,re.M|re.S)}
    deps={name:set(re.findall(r'\b(\w+)\(',body)) & defs.keys() - {name}
          for name,body in defs.items()}
    library={m[1] for m in re.finditer(pattern,(s/'audio.lsrk').read_text(),re.M|re.S)}
    helpers=set()
    clones=[]
    for name,case,fn,before,after in cases:
        root='test_ga_'+case
        assert fn in defs and before in defs[fn] and before!=after,(name,fn)
        # Intersection of reachable callees with callers of the changed function.
        reachable={root}
        while True:
            more=set.union(*(deps[x] for x in reachable))-reachable
            if not more:break
            reachable.update(more)
        assert fn in reachable, name
        changed={fn}
        while True:
            more={f for f in reachable-changed if deps[f]&changed}
            if not more:break
            changed.update(more)
        # Unchanged test helpers outside the library are shared unrenamed.
        helpers.update(f for f in reachable-changed if f not in library)
        for f in sorted(changed):
            body=defs[f]
            if f==fn:body=body.replace(before,after,1)
            def rename(match):
                x=match[0]
                if x==root:return 'test_ga_mut_'+name
                if x in changed:return 'ga_mut_'+name+'_'+x
                return x
            clones.append(re.sub(r'\b\w+(?=\()',rename,body))
    path=s/'mutants.lsrk'
    shared=[defs[f] for f in sorted(helpers)]
    path.write_text((s/'audio.lsrk').read_text()+'\n'.join(shared+clones))
    r=subprocess.run([os.environ['LASER'],'test',path],text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (s/'mutants.log').write_text(r.stdout)
    killed=set(re.findall(r'FAIL test_ga_mut_(\w+): pilot=Ok\(0\) arm1=`test_ga_mut_\1 0 0` arm2=`test_ga_mut_\1 0 0`',r.stdout))
    for name,value in [('audit_F','18446744073709551616'), ('audit_T','-1')]:
        # Checked position addition and pre-start subtraction must overflow
        # specifically, including the out-of-range mathematical value.
        marker=f'test_ga_mut_{name}'
        expected=f'arm1=`{marker} 2 0` arm2=`{marker} 2 0`'
        if any(f'FAIL {marker}: pilot=Err("Trap(Overflow' in line and
               f'integer overflow: {value} outside Scalar(U64)' in line and
               expected in line for line in r.stdout.splitlines()):
            killed.add(name)
        else:
            killed.discard(name)
    missing={row[0] for row in cases}-killed
    print('Three-arm mutation refusals',len(killed),'of',len(cases),flush=True)
    if missing:
        print(r.stdout[:400])
        raise RuntimeError(sorted(missing))
    return sorted(killed)
if __name__=='__main__':run()
