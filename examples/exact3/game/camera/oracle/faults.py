import os,subprocess
from pathlib import Path
w=Path(os.environ['TMPDIR'])
src=(w/'tests.lsrk').read_text()
faults=[
    ('half_limit','if hl<=64.0:', 'if hl<64.0:'),
    ('margin','and x<0.5): return 372','and x<=0.5): return 372'),
    ('parallel','gm_v3_length_squared(right)<=0.0: return 365','gm_v3_length_squared(right)<=0.0: return 0'),
    ('ease','return t*(two-t)','return t*(t-two)'),
    ('outside','for i in 0..<count:\n\t\tlet q=cam_project','for i in 0..<(count-1):\n\t\tlet q=cam_project'),
    ('fade','/scale\n\tlet six: f32=6.0','/scale\n\tlet six: f32=5.0'),
    ('pole','-pole<x and x<=y','-pole<=x and x<=y'),
    ('order','if status!=0: return status\n\t\tlet e=cam_extents','if status==255: return status\n\t\tlet e=cam_extents'),
    ('forward','if op==1: return 0\n\treturn cam_validate(shot.lens)','if op==1: return cam_validate(shot.lens)\n\treturn cam_validate(shot.lens)'),
    ('inactive','var prior=s.last','var prior=s.first'),
    ('leaf_lens','if s.kind<=3:\n\t\tlet status=cam_check_lens','if s.kind<3:\n\t\tlet status=cam_check_lens'),
    ('follow_hook','motion=a[34]!=0\n\t\t\tapply=false','motion=a[34]!=0\n\t\t\tapply=true'),
    ('hold_cache','if s.kind!=4 or s.fault!=11:\n\t\t\ts.last=held','if true:\n\t\t\ts.last=held'),
    ('nodes','s.fault==22: s.nodes=s.nodes+1','s.fault==22: s.nodes=s.nodes+2'),
    ('long_arc','duration: s.span, nearer: s.fault!=13)\n\t\tlet status=cam_check_lens(edit s:, l: shot.lens)\n\t\tif status!=0: return status\n\tif op==1:','duration: s.span, nearer: s.fault!=12)\n\t\tlet status=cam_check_lens(edit s:, l: shot.lens)\n\t\tif status!=0: return status\n\tif op==1:'),
    ('extrapolated','let status=cam_check_lens(edit s:, l: shot.lens)\n\t\tif status!=0: return status\n\tif op==1:','let status=cam_check_lens(edit s:, l: shot.lens)\n\t\tif false: return status\n\tif op==1:'),
    ('phase_bits','as_u32(ph&65535))/scale','as_u32(ph&65534))/scale'),
    ('finite_max','if gm_finite(v): trauma=gm_max','if true: trauma=gm_max'),
    ('absent','else if a[15]!=0: trauma=f32_from_bits(a[16])','else if true: trauma=f32_from_bits(a[16])'),
    ('absent_word','else if a[15]!=0: trauma=f32_from_bits(a[16])','else if a[16]!=0: trauma=f32_from_bits(a[16])'),
    ('axis_exact','if hi-lo<=two*e: return false','if hi-lo<two*e: return false'),
    ('axis_equal','return not (lo+e<=hi-e)','return not (lo+e<hi-e)'),
    ('axis_middle','if hi-lo<=two*e: return cam_mid','if hi-lo<two*e: return cam_mid'),
    ('zone_edge','<=half*(b.x1-b.x0)*s.zone.x','<half*(b.x1-b.x0)*s.zone.x'),
    ('absent_target','else if a[15]!=0: pos=gm_v3_add(a: p, b: extra)','else if a[14]!=0: pos=gm_v3_add(a: p, b: extra)'),
    ('absent_moving','shot: held, moving: false, hook: false)\n\tvar moving','shot: held, moving: true, hook: false)\n\tvar moving'),
    ('lead_creep','snap: 0.00001, broken: false)','snap: 0.00001, broken: true)'),
    ('edge_x0','if not q.ok or q.xy.x<b.x0-eps or q.xy.x>b.x1+eps or q.xy.y<b.y0-eps or q.xy.y>b.y1+eps:','if not q.ok or q.xy.x<=b.x0-eps or q.xy.x>b.x1+eps or q.xy.y<b.y0-eps or q.xy.y>b.y1+eps:'),
    ('edge_x1','if not q.ok or q.xy.x<b.x0-eps or q.xy.x>b.x1+eps or q.xy.y<b.y0-eps or q.xy.y>b.y1+eps:','if not q.ok or q.xy.x<b.x0-eps or q.xy.x>=b.x1+eps or q.xy.y<b.y0-eps or q.xy.y>b.y1+eps:'),
    ('edge_y0','if not q.ok or q.xy.x<b.x0-eps or q.xy.x>b.x1+eps or q.xy.y<b.y0-eps or q.xy.y>b.y1+eps:','if not q.ok or q.xy.x<b.x0-eps or q.xy.x>b.x1+eps or q.xy.y<=b.y0-eps or q.xy.y>b.y1+eps:'),
    ('edge_y1','if not q.ok or q.xy.x<b.x0-eps or q.xy.x>b.x1+eps or q.xy.y<b.y0-eps or q.xy.y>b.y1+eps:','if not q.ok or q.xy.x<b.x0-eps or q.xy.x>b.x1+eps or q.xy.y<b.y0-eps or q.xy.y>=b.y1+eps:'),
    ('loan_exact','while capacity<end: capacity=capacity*2','while capacity<=end: capacity=capacity*2'),
    ('loan_double','while capacity<end: capacity=capacity*2','while capacity<end: capacity=capacity*3'),
    ('orbit_hook','c.lens=cam_lens(l: s.lens, t:)\n\t\t\t\treturn cam_publish(edit s:, op:, a:, shot: c, moving: false, hook: true)','c.lens=cam_lens(l: s.lens, t:)\n\t\t\t\treturn cam_publish(edit s:, op:, a:, shot: c, moving: false, hook: false)'),
    ('zero_half_life','if gm_v3_eq(a:, b:) or hl<=0.0: return b','if gm_v3_eq(a:, b:) or hl<0.0: return b'),
    ('snap_equal','gm_v3_sub(a: b, b: next))<=e*e: return b','gm_v3_sub(a: b, b: next))<e*e: return b'),
    ('angle_snap','gm_abs(cam_wrap(b-next))<=snap: return b','gm_abs(cam_wrap(b-next))<snap: return b'),
    ('wrap_pi','let pi=f32_from_bits(0x40490fdb)\n\tlet tau','let pi=f32_from_bits(0x40490fda)\n\tlet tau'),
    ('orthogonal','if nearer and dot<0.0:','if nearer and dot<=0.0:'),
    ('arc_threshold','if dot>almost or','if dot>=almost or'),
    ('room_size','t.size.width==0.0 or t.size.height==0.0 or','t.size.width==0.0 and t.size.height==0.0 or'),
    ('tame_min','square>=f32_from_bits(0x00800000)): return v','square>f32_from_bits(0x00800000)): return v'),
    ('rotation_min','or square<f32_from_bits(0x00800000):','or square<=f32_from_bits(0x00800000):'),
    ('high_tick','as_u32(s.sample_tick>>32)','as_u32(s.sample_tick<<32)'),
    ('high_revision','as_u32(s.rev>>32)','as_u32(s.rev<<32)'),
    ('saturation','if s.elapsed!=0xffffffff: s.elapsed=s.elapsed+1','s.elapsed=s.elapsed+%1'),
    ('state','if status>=100:\n\t\tlet _=cam_refusal', 'if status>400:\n\t\tlet _=cam_refusal'),
    ('debug_small','mag!=0 and mag<0x38d1b717','mag!=0 and mag<=0x38d1b717'),
    ('debug_large','mag>=0x5a0e1bca and','mag>0x5a0e1bca and'),
    ('choice_high','|(as_u64(fields[3])<<32)','|(as_u64(fields[3])<<31)'),
    ('refusal','fields[1]=209','fields[1]=109'),
    ('reply','w[198]=cam_bit(s.reply.cut)','w[198]=cam_bit(s.reply.moving)'),
    ('configuration','if x>scale: return 377','if x>=scale: return 377'),
    ('collection','dst[used+2]=row[2]', 'dst[used+2]=row[0]'),
    ('projection','s.height=s.shown_h', 's.height=s.want_h'),
    ('script','gm_sin(time*0.2)*1.2','gm_sin(time*0.2)*1.1'),
    ('inset','s.width-i.left-i.right','s.width-i.left+i.right'),
    ('zero','gm_max(a: 0.0, b: s.width-i.left-i.right)','gm_max(a: s.width-i.left-i.right, b: 0.0)'),
    ('lead','s.lead_hl, snap:', 's.half_life, snap:'),
    ('sweep','s.goal=s.requested*fraction','s.goal=s.requested'),
    ('fit','let pad: f32=0.0001','let pad: f32=0.001'),
    ("noise","s.trauma, lo: 0.0, hi: 1.0","s.trauma, lo: 0.0, hi: 0.25"),
    ("blend","s.fault!=14","s.fault==14"),
    ("director","s.mixing and s.fault!=23","s.mixing and s.fault==23"),
]
for name,old,new in faults:
    assert src.count(old)==1,old
    path=w/(name+'.lsrk')
    path.write_text(src.replace(old,new))
    result=subprocess.run([os.environ['LASER'],'test',path],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (w/(name+'.log')).write_text(result.stdout)
    assert result.returncode and 'FAIL test_cam_' in result.stdout, (name,result.stdout[:500])
    print('refused', name)
(w/'faults.txt').write_text('\n'.join(name for name,_,_ in faults))
