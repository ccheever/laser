"""Pin reviewed producer bodies in addition to the executable bypass controls.

An adapter that calls K and then computes the same answer in Rust is
observationally identical. Check the generated caller itself. This is a
source control, separate from the wrong-result and skip executions.
"""
from hashlib import sha256
from pathlib import Path
import csv
import re

def callers(text):
    starts=list(re.finditer(r'^( *)(?:pub(?:\(crate\))? )?fn (\w+)',text,re.M))
    for start in starts:
        end=text.find('\n'+start[1]+'}',start.end())
        if end!=-1:
            yield start[2],text[start.start():end+len(start[1])+2]

def entries(src,group):
    for row in csv.DictReader((group/'coverage.csv').open()):
        if row['kind']!='src': continue
        path=row['rust_path'].split('/src/')[1]
        text=(src/path).read_text()
        seen=[]
        for name,body in callers(text):
            calls=re.findall(r'::(rc_\w+)\(',body)
            seen.extend(calls)
            if calls: yield path,name,body,calls
        assert sorted(seen)==sorted(re.findall(r'::(rc_\w+)\(',text)),path

def receipt(path,name,body,calls):
    return '\t'.join([path,name,','.join(calls),sha256(body.encode()).hexdigest()])

def review(src,group):
    return '\n'.join(receipt(*row) for row in entries(src,group))+'\n'

def check(src,group,original):
    # The slot adapter runs after our row conversion. Check the produced
    # route provider as well as the reviewed row consumer.
    renderer=(src/'renderer.rs').read_text()
    assert 'header: crate::rc_native::RcSlotTable,' in renderer
    assert 'rows: Vec<crate::rc_native::RcSlotRoute>' in renderer
    assert '::rc_slot_find(&self.header,&self.rows,id).unwrap().try_into().ok()' in renderer
    assert 'self.header.slots.try_into()' in renderer
    adding=(src/'adding.rs').read_text()
    assert adding.count('.producer_of.next()')==3 and '.slots.len()' not in adding
    gpu=(src/'gpu.rs').read_text()
    assert 'epoch: crate::rc_native::RcDeviceEpoch' in gpu
    assert '::rc_writer_buffer(&mut tail,1,n,n)' in gpu
    assert 'w.written=tail.written;' in gpu
    expected=(group/'oracle/callers.tsv').read_text()
    if review(src,group)!=expected:
        raise ValueError('producer caller differs from reviewed adapter')
    approved=set(expected.splitlines())
    keys=set()
    controls=0
    for path,name,body,calls in entries(src,group):
        original_text=(original/path).read_text()
        stock=[s for n,s in callers(original_text) if n==name]
        # Inspect a Rust fallback after the original calls. For helper
        # methods introduced by the adapter, restore the stock file.
        for entry in set(calls):
            assert '::'+entry+'(' in body
            if stock:
                fallback=stock[0].split('{',1)[1]
                variant=body[:body.rindex('}')].rstrip()+';\n'+fallback
                assert receipt(path,name,variant,calls) not in approved
            else:
                assert '::'+entry+'(' not in original_text
            controls+=1
            keys.add(entry)
    return dict(entries=sorted(keys),caller_entries=controls)

# Corrupt only successful results or output rows in the test binding.
FAULTS={
    'rc_writer_new':'out_ret.count=1;',
    'rc_writer_buffer':'writer.written=0;',
    'rc_adding_new':'out_ret.session=0;',
    'rc_adding_add':'out_ret=0;',
    'rc_adding_capabilities':'out_ret=0;',
    'rc_row_extent':'out_ret=0;',
    'rc_rows_push':'out_ret=0;',
    'rc_geometry_issue':'out_ret.owner=0;',
    'rc_geometry_shape':'out_ret.elements=0;',
    'rc_post_actions':'out_ret=0;',
    'rc_layer_install':'hooks.layers=0; out_ret=0;',
    'rc_sync_payload':'out_ret=false;',
    'rc_sync_users':'out_ret=0;',
    'rc_sync_geometry':'out_ret=0;',
    'rc_draw_subscribe':'row.install=0;',
    'rc_scene_append':'book.used=0;',
    'rc_scene_linear':'out_ret=1u64<<32;',
    'rc_next_mip':'out_ret=0;',
    'rc_producer_pixel':'row.integer_scale=0;',
    'rc_producer_upload':'out_ret.mips=0;',
    'rc_array_measure':'out_ret.stride=0;',
    'rc_loan_push':'cursor.used=0;',
    'rc_loan_group':'out_ret.first=0;',
    'rc_loan_shrink':'span.count=2;',
}

def direct_results(work,direct):
    import os,subprocess
    refused=[]
    for name in FAULTS:
        p=subprocess.run([work/'direct'],cwd=work/'overlay/game',text=True,
            env=dict(os.environ,RC_CHECK_CALL='replace_'+name),
            stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        (work/('replace-'+name+'.log')).write_text(p.stdout)
        assert p.returncode and 'REPLACED '+name in p.stdout and 'panicked' in p.stdout,name
        refused.append(name)
    direct['refused_replacements']=refused
