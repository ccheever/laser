"""Render each observation separately so a failing vector keeps its index."""
import json
from pathlib import Path


def lit(s):
    return 'b"' + ''.join(chr(x) if 32 <= x < 127 and x not in (34, 92)
                           else f'\\x{x:02x}' for x in s.encode()) + '"'


def flag(v):
    return str(v).lower()


def end_case(args, status, first, text):
    run, closed, r = args
    why = r.get('store_close')
    return f"""\tlet left=SesLaunchEnd(unsaved:{r['unsaved']},refused:{r['refused']},unconfirmed:{r['unconfirmed']},within:{r['within_ms']},replies:{r.get('unstored_replies',0)},store:{int(why is not None)})
\treturn ses_launch_end_case(run_ok:{flag(run)},closed_ok:{flag(closed)},left:,why:{lit(why or '')},status:{status},first:{first},expected:{lit(text)})
"""


def digest_case(data, seed, digest, identity, session):
    path = 'b"' + ''.join(f'\\x{x:02x}' for x in data) + '"'
    return f"""\tlet path={path}
\tif ses_launch_digest(seed:{seed},bytes:path)!={digest}: return false
\tif ses_launch_identity(path)!={identity}: return false
\treturn ses_launch_session_identity(dir:path,stamp:b"(47, SystemTime {{ tv_sec: 0, tv_nsec: 123 }})")=={session}
"""


def replay():
    source = Path('oracle/replay.lsrk').read_text()
    for feature in ('startup','actor','scene','queue','streams','walk','identity','tail','index'):
        source += '\n'+Path('oracle/'+feature+'-tests.lsrk').read_text()
    for i, line in enumerate(Path('oracle/vectors.jsonl').read_text().splitlines()):
        kind, *args = json.loads(line)
        source += f'\npub fn test_ses_launch_{kind}_{i}() -> bool:\n'
        source += {'end': end_case, 'digest': digest_case, 'launch': launch_case, 'scene': scene_case, 'replace': replace_case}[kind](*args)
    return source


def launch_case(name, compile, published, attached, wire):
    body = [f'// {name}',
            'var f=ses_start_app_with_data(session:1,epoch:1,app:1,data:1,link:1)',
            'if f.request.op!=3: return false']
    if compile is not None:
        body += [f'let why=ses_launch_compile_status({lit(compile)})',
                 'if not ses_launch_step(edit f:,status:why,resource:0,payload:1,expected:5): return false',
                 'if f.request.payload!=1: return false',
                 'if not ses_launch_step(edit f:,status:0,resource:1,payload:0,expected:7): return false']
    else:
        body.append('if not ses_launch_step(edit f:,status:0,resource:1,payload:1,expected:7): return false')
    body += ['let proc=ses_launch_proc(tag:f.plan.tag,link:1)',
             f'if (proc.request.op==10)!={flag(published)}: return false',
             f'if (ses_start_for(step:3,ok:true,special:false,app:true)==11)!={flag(attached)}: return false',
             'var next:u64=1']
    for i,(seq,closing,observed,action) in enumerate(wire):
        body += [f'let row{i}=ses_launch_line(next:,seq:{seq},parsed:true,closing:{flag(closing)})',
                 f'if row{i}.seq!={observed} or row{i}.action!={action}: return false',
                 f'next=row{i}.next']
    body.append('return next==2')
    return ''.join('\t'+line+'\n' for line in body)


def scene_case(node, prop, y, h, z, result):
    text=(result.get('Ok') or result.get('Err') or '')
    code = len(text.encode()) * (-1 if 'Err' in result else 1)
    return (f'\treturn ses_launch_scene_case(node:{node},property:{lit(prop)},y:{y},height:{h},z:{z},'
            f'expected:{lit(text)},code:{code})\n')


def replace_case(order, answer):
    return f"""	facets fuel
	var rows:FixedArray[SesLaunchColour,2]=fixed_new()
	rows[0]=SesLaunchColour(key:7,light:{order[0]})
	rows[1]=SesLaunchColour(key:7,light:{order[1]})
	var buffer:FixedArray[u8,9]=fixed_new()
	if ses_launch_colour(rows:rows.as_slice(),node:7,edit dst:buffer.as_mut_slice())!=9: return false
	return buffer.as_slice().eq_at(0,{lit(answer)})
"""
