"""Deliberate call-then-discard faults for the scratch Cargo overlay."""
from harvest import splice

# All challenges are successful ABI results with a different public answer.
changes={
    'ea_valid_segment':'out_ret=!out_ret;',
    'ea_view_project':'dst[39]=42f32.to_bits();',
    'ea_view_default':'w[7]=42f32.to_bits();',
    'ea_lookup_edges':'dst[0]=42f32.to_bits();',
    'ea_lookup_segment':'dst[0]=42f32.to_bits();',
    'ea_sample_status':'out_ret=1;',
    'ea_view_message':'if code!=1 {return ea_view_message(1,dst)}',
    'ea_collection_kind':'out_ret=0;',
    'ea_collection_id':'out_ret^=1;',
    'ea_origin_detail':'dst[0]=b\'!\';',
    'ea_page_message':'dst[0]=b\'!\';',
}

def wrap(source,stock,marker,*names,start='',original=None):
    if original is None:
        pos=stock.index('{',stock.index(marker,stock.index(start)))+1
        end=pos
        depth=1
        while depth:
            depth+=(stock[end]=='{')-(stock[end]=='}')
            end+=1
        original=stock[pos:end-1]
    test=' || '.join(f'ea_k::discard("{name}")' for name in names)
    return splice(source,marker,'''
    let native=(|| { @body })();
    if '''+test+''' {'''+original+'''} else {native}
''',source.index(start))

def viewport(view,stock):
    stock=stock.replace('pub const fn ','pub fn ')
    for marker,name in [('new','view_project'),('is_valid','valid_segment'),
                        ('segment','lookup_segment'),('edges_or','lookup_edges')]:
        view=wrap(view,stock,'pub fn '+marker+'(','ea_'+name)
    view=wrap(view,stock,'fn default()','ea_view_default',start='impl Default for ViewportSample')
    return wrap(view,stock,'pub fn validate(','ea_sample_status','ea_view_message',start='impl ViewportFold {')

def collections(door,stock):
    door=wrap(door,stock,'pub fn kind(','ea_collection_kind')
    door=wrap(door,stock,'pub fn collection_id(','ea_collection_id',
              original='store::origin::collection_id(app_id,name)')
    for kind,name in [('PageRefused','ea_page_message'),('ReplaceRefusal','ea_origin_detail')]:
        # A formatter cannot take its bytes back. Suppress the write after
        # the native call only in this fault, then run the real stock fmt.
        pos=door.index('ea_k::'+name+'(')
        end=door.index('\n',pos)
        door=door[:end]+f'\n    if ea_k::discard("{name}") {{return Ok(())}}'+door[end:]
        door=wrap(door,stock,'fn fmt(',name,start='impl std::fmt::Display for '+kind)
    return door
