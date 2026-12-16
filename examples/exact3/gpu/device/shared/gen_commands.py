"""Generates the simple pushes of shared/command.lsrk (between markers).
`python3 gen_commands.py command.lsrk` rewrites them; with `--check` first
it exits 1 when the committed pushes differ from what it generates."""
import re, sys
# wire item: (path, type) with type: u8 u32 i32 u64 h:K e:N samples
REC = {
 'GdHandle': None,
 'GdByteRange': [('offset','u32'),('length','u32')],
 'GdRect': [('x','u32'),('y','u32'),('width','u32'),('height','u32')],
 'GdSpan': [('start','u32'),('end','u32')],
 'GdBufferDesc': [('size','u64'),('usage','u32')],
 'GdTextureDesc': [('width','u32'),('height','u32'),('format','e:16'),('usage','u32'),('samples','samples'),('layers','u32')],
 'GdViewport': [(f,'u32') for f in ['x','y','width','height','min_depth','max_depth']],
 'GdBlendConstant': [(f,'u32') for f in ['red','green','blue','alpha']],
 'GdComputePipelineDesc': [('layout','h:7'),('shader','h:4'),('entry','GdByteRange')],
 'GdShaderKey': 'key',
}
SIZE={'u8':1,'u32':4,'i32':4,'u64':8,'samples':4}
CMDS = [
 (0,'create_buffer',[('h','h:0'),('desc','GdBufferDesc')]),
 (1,'create_texture',[('h','h:1'),('desc','GdTextureDesc')]),
 (2,'create_texture_view',[('h','h:2'),('texture','h:1')]),
 (4,'create_shader_module',[('h','h:4'),('source','GdByteRange'),('requires','u32')]),
 (9,'destroy',[('h','h:any')]),
 (10,'write_buffer',[('buffer','h:0'),('offset','u64'),('bytes','GdByteRange')]),
 (11,'write_texture',[('texture','h:1'),('region','GdRect'),('bytes','GdByteRange'),('bytes_per_row','u32'),('layer','u32')]),
 (13,'set_pipeline',[('h','h:8')]),
 (14,'set_bind_group',[('index','u32'),('h','h:6')]),
 (15,'set_vertex_buffer',[('slot','u32'),('buffer','h:0'),('offset','u64'),('size','u64')]),
 (16,'set_index_buffer',[('buffer','h:0'),('format','e:2'),('offset','u64'),('size','u64')]),
 (17,'set_viewport',[('viewport','GdViewport')]),
 (18,'set_scissor',[('rect','GdRect')]),
 (19,'draw',[('vertices','GdSpan'),('instances','GdSpan')]),
 (20,'draw_indexed',[('indices','GdSpan'),('base_vertex','i32'),('instances','GdSpan')]),
 (21,'draw_indirect',[('buffer','h:0'),('offset','u64')]),
 (22,'draw_indexed_indirect',[('buffer','h:0'),('offset','u64')]),
 (23,'end_render_pass',[]),
 (24,'read_texture',[('texture','h:1'),('into','u64')]),
 (26,'create_mip_texture',[('h','h:1'),('desc','GdTextureDesc'),('levels','u32')]),
 (27,'write_texture_mip',[('texture','h:1'),('region','GdRect'),('bytes','GdByteRange'),('bytes_per_row','u32'),('layer','u32'),('mip','u32')]),
 (28,'create_baked_shader_module',[('h','h:4'),('key','GdShaderKey'),('requires','u32')]),
 (29,'set_blend_constant',[('constant','GdBlendConstant')]),
 (30,'copy_texture',[('source','h:1'),('region','GdRect'),('target','h:1'),('x','u32'),('y','u32')]),
 (31,'create_compute_pipeline',[('h','h:9'),('desc','GdComputePipelineDesc')]),
 (33,'set_compute_pipeline',[('h','h:9')]),
 (34,'set_compute_bind_group',[('index','u32'),('h','h:6')]),
 (35,'dispatch_workgroups',[('x','u32'),('y','u32'),('z','u32')]),
 (36,'dispatch_workgroups_indirect',[('buffer','h:0'),('offset','u64')]),
 (37,'end_compute_pass',[]),
 (38,'read_buffer',[('buffer','h:0'),('offset','u64'),('size','u64'),('into','u64')]),
 (39,'create_texture_view_mip',[('h','h:2'),('texture','h:1'),('base_mip','u32'),('mip_count','u32')]),
 (40,'create_anisotropic_sampler',[('h','h:3'),('desc','GdSamplerDesc'),('anisotropy','u8')]),
 (3,'create_sampler',[('h','h:3'),('desc','GdSamplerDesc')]),
]
def items(path,ty):
    if ty.startswith('h:'): return [(path,ty)]
    if ty in SIZE or ty.startswith('e:'): return [(path,ty)]
    if ty=='GdShaderKey': return [(path,'key')]
    if ty=='GdSamplerDesc': return [(path,'sampler')]
    out=[]
    for f,t in REC[ty]: out+=items(path+'.'+f,t)
    return out
def ptype(ty):
    if ty.startswith('h:'): return 'GdHandle'
    if ty in ('u8','u32','samples') or ty.startswith('e:'): return 'u32'
    return ty
out=[]
for tag,name,params in CMDS:
    wire=[]
    for p,t in params: wire+=items(p,t)
    req=[]; n=4; var=None
    for path,t in wire:
        if t.startswith('h:'):
            req.append(f'{path}.kind<10' if t=='h:any' else f'{path}.kind=={t[2:]}'); n+=8
        elif t.startswith('e:'): req.append(f'{path}<{t[2:]}'); n+=4
        elif t=='samples': req.append(f'({path}==1 or {path}==2 or {path}==4)'); n+=4
        elif t=='u8': req.append(f'{path}<256'); n+=1
        elif t=='key': n+=32
        elif t=='sampler':
            req+= [f'{path}.address<3',f'{path}.mag<2',f'{path}.min<2',f'{path}.mipmap<2',f'{path}.has_compare<2',f'{path}.compare<8']
            n+=17; var=f'{path}.has_compare'
        else: n+=SIZE[t]
    if tag==9: n+=4
    sig=', '.join(f'{p}: {ptype(t)}' for p,t in params)
    sig=f'pub fn gd_cmd_{name}(edit s: GdStream, edit cmds: Slice[u8]'+(', '+sig if sig else '')+') -> u32:'
    L=[sig]
    if req: L.append('\trequires '+' and '.join(req))
    size=f'{n}' if not var else f'{n}+4*as_u64({var})'
    L.append(f'\tlet code=gd_open(s:,cmds: cmds.len,n: {size})')
    L.append('\tif code!=0: return code')
    L.append(f'\tvar p=gd_w32(edit b: cmds,p: s.used,x: {tag})')
    if tag==9: L.append('\tp=gd_w32(edit b: cmds,p:,x: h.kind)')
    for path,t in wire:
        if t.startswith('h:'): L.append(f'\tp=gd_wh(edit b: cmds,p:,h: {path})')
        elif t=='u64': L.append(f'\tp=gd_w64(edit b: cmds,p:,x: {path})')
        elif t=='u8': L.append(f'\tp=gd_w8(edit b: cmds,p:,x: {path})')
        elif t=='i32': L.append(f'\tp=gd_w32(edit b: cmds,p:,x: as_u32({path}))')
        elif t=='key': L.append(f'\tp=gd_wkey(edit b: cmds,p:,key: {path})')
        elif t=='sampler': L.append(f'\tp=gd_wsampler(edit b: cmds,p:,d: {path})')
        else: L.append(f'\tp=gd_w32(edit b: cmds,p:,x: {path})')
    L.append('\treturn gd_close(edit s:,p:)')
    out.append('\n'.join(L))
check=sys.argv[1]=='--check'
path=sys.argv[-1]
old=open(path).read()
begin='// BEGIN generated pushes (shared/gen_commands.py)\n'; end='// END generated pushes\n'
body=begin+'\n\n'.join(out)+'\n'+end
src=re.sub(r'// BEGIN generated pushes [^\n]*\n.*?'+re.escape(end),lambda m: body,old,flags=re.S)
if src==old and body not in old: src=old.rstrip('\n')+'\n\n'+body
if check:
    if src!=old: sys.exit(f'{path}: the generated pushes differ from shared/gen_commands.py; rerun it')
    print('generated pushes are current')
else:
    open(path,'w').write(src)
