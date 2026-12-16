"""Try focused Pilot refusals first, then batch the remaining three-arm runs."""
import subprocess
import os
from pathlib import Path
import group

scratch = Path(os.environ['EA_BUILD'])
source = (scratch / 'api.lsrk').read_text()
source += Path('oracle/replay.lsrk').read_text() + (scratch/'small.lsrk').read_text()
mutants = [
    ("exponent 13", "n>=start+16", "n>=start+17"),
    ("one byte short", "n>dst.len: return -1\n\tfor i in 0..<n: dst[i]=ca_byte", "n>dst.len+1: return -1\n\tfor i in 0..<n: dst[i]=ca_byte"),
    ("styled width", "if definite and offer<width", "if definite and offer>width"),
    ("first missing", "if (seen&(1<<i))==0: return i", "if (seen&(1<<i))!=0: return i"),
    ("Cargo unit byte order", "byte>>4)", "byte>>3)"),
    ("duplicate receiver", "if count!=1: errors+=1", "if count==0: errors+=1"),
    ("counter commit", "counter.value+=1", "counter.value+=2"),
    ("flight failure", "if request==256 and not success", "if request==256 and success"),
    ("mixed family", "r.status!=1 or r.session==0", "r.status!=1 and r.session==0"),
    ("native findings", "prefix: true): native=findings", "prefix: false): native=findings"),
    ("clock duplicate", "(state.mask&bit)!=0", "(state.mask&bit)==0"),
    ("clock scalar", "if state.mask==4: next.observed", "if state.mask==3: next.observed"),
    ("refusal update", "info.owner+=1", "info.owner+=2"),
    ("state before scene", "if base_compare(a: before, b: after)!=0", "if base_compare(a: before, b: after)==0"),
    ("response suffix", "dst[end]=125\n\treturn as_i64(end+1)", "dst[end]=93\n\treturn as_i64(end+1)"),
    ("enum names", "if cmp==0: duplicate=true", "if cmp==0: duplicate=false"),
    ("receiver configuration", "flags==7 and base_compare", "flags==8 and base_compare"),
    ("A1 posture", "f.posture>1: return 5", "f.posture>2: return 5"),
    ("A2 grid", "if grid>4: return 7", "if grid>5: return 7"),
    ("A4 recovery", "if recovery>1 or", "if recovery>2 or"),
    ("A5 step", "if done>3: return EA_APP_REFUSED", "if done>4: return EA_APP_REFUSED"),
    ("A6 refusal", "if tag>14 or", "if tag>15 or"),
    ("A9 mask", "seen<16 and", "seen<=16 and"),
    ("A14 segments", "grid!=as_u32(f.segment_count)", "grid<as_u32(f.segment_count)"),
    ("F3 fallback", "if end== -1: end=ea_ignore_growing(s)", "if end== -1: return false"),
    ("M4 reserved ack", "if ack.stamp==0 or ack.stamp!=", "if false or ack.stamp!="),
    ("M5 half clear", "let clear=r.width==0.0 and r.height==0.0", "let clear=r.width==0.0 or r.height==0.0"),
    ("M6 reserved generation", "if stamp==0 or stamp>=4294967295:", "if false or stamp>=4294967295:"),
    ("active receiver", "receiver!=state.receiver", "receiver==state.receiver"),
    ("reentry", "if state.outstanding: return EA_OUT_OF_ORDER", "if not state.outstanding: return EA_OUT_OF_ORDER"),
    ("request storage", "payload.count>storage.len-payload.start", "payload.count>storage.len-payload.start+8"),
    ("draw list flag", "if frame: n=gm_add", "if not frame: n=gm_add"),
    ("draw list offset", "ends[count]=n", "ends[count]=0"),
    ("draw box", "f32_from_bits(words[i])", "f32_from_bits(words[0])"),
    ("drawing failure", "EaFailureTag.Drawer: return 1", "EaFailureTag.Drawer: return 0"),

    ("image duplicate", "if (seen&bit)!=0: return 256", "if (seen&bit)!=0: return seen"),
    ("image source", "words[4]=as_u64(n)<<32", "words[4]=as_u64(n)"),
    ("image caption", "captions[index]==0", "captions[index]!=0"),
    ("image range", "parts[i]>4294967295", "parts[i]>4294967296"),
    ("origin key", "key exists at write ", "key exists in write "),
    ("origin detail", "correct the window cut", "correct a window cut"),
    ("origin quoting", "collection \")", "objects \")"),
    ("origin store", "shorten the rows or submit fewer writes", "shorten the rows"),

    ("hash finalization", "v.c=v.c^255", "v.c=v.c^254"),
    ("mint lock", "if state[1]!=0: return 0", "if state[1]==0: return 0"),
    ("comparison order", "return 256+done", "return 255+done"),
    ("issue ticket", "dst[3]=cap.info.ticket", "dst[3]=cap.info.owner"),
    ("staged sample", "if err==0: staged=sample", "if err!=0: staged=sample"),
    ("default fold", "w[1]=as_u32(f.cols)", "w[1]=0"),
    ("scope", "if scope!=requested:", "if scope==requested:"),
    ("store refusal", "send the missing successor", "skip the missing successor"),
    ("origin refusal", "preserve the rows and reopen", "discard the rows and reopen"),
    ("collection prefix", "part.len>>(24-i*8)", "part.len>>(i*8)"),
    ("location", "let result=loc_location_of(edit a: arena, raw: s)", "let result=s"),
    ("issue owner", "generation: c.generation, owner:, kind:", "generation: c.generation, owner: 0, kind:"),
    ("capture", "captured.secure_at_capture=false", "captured.secure_at_capture=true"),
    ("UTF-8", "base_validate(bytes)!=as_u64(count)", "base_validate(bytes)>as_u64(count)"),
    ("scroll phase", "if completed: phase=EA_COMPLETED", "if not completed: phase=EA_COMPLETED"),
    ("scroll separator", "scratch[i]=47", "scratch[i]=48"),
    ("canvas incarnation", "ack.stamp!=incarnation.stamp", "ack.stamp==incarnation.stamp"),
    ("canvas session", "ack.shown.session!=incarnation.session", "ack.shown.session==incarnation.session"),
    ("arrival JSON", "if a.observed==0: return base_display", "if a.ingress!=0: return base_display"),
    ("arrival decode", "if bytes[at]!=123:", "if bytes[at]==123:"),
    ("image size", "if r.revision==0 or r.revision>header.revision", "if r.revision==0 or r.revision>=header.revision"),
    ("image conflict", "prior.width!=r.width or prior.height", "prior.width==r.width or prior.height"),
    ("image write", "live[index*6+5]=as_u64(f32_to_bits(r.width))", "live[index*6+5]=as_u64(f32_to_bits(r.height))"),
    ("image wire", "ea_image_dimension(v: item.width,", "ea_image_dimension(v: item.height,"),
    ("image escaping", "if x==10: code=110", "if x==10: code=116"),
    ("op kind", "return op.tag", "return 0"),
    ("reply kind", "return reply.tag", "return 0"),
    ("oversize", "bits: r.actual,", "bits: r.limit,"),
    ("different rows", "retry with the committed page rows", "retry with other rows"),
    ("turn mapping", "result.arrival=arrival", "result.arrival=turn.arrival"),
    ("clock mapping", "if ea_needs_firing(cause):", "if not ea_needs_firing(cause):"),
    ("timed replay", "if method==EA_METHOD_REPLAY_DELIVERY:", "if method==EA_METHOD_RESIZE_RECORDED:"),
    ("worker release", "response.value=1", "response.value=0"),
    ("key policy", "kind: 6, request: 0, value:, secure_at_capture: secure", "kind: 6, request: 0, value:, secure_at_capture: false"),
    ("viewport font", "or s.font<=0.0", "or s.font<0.0"),
    ("hinge", "not ea_nonnegative(f.hinge_w)", "false"),
    ("keyboard", "not ea_nonnegative(s.keyboard_height)", "false"),
    ("region finite", "if not r.present: return 0", "if r.present: return 0"),
    ("session", "and c.session!=session", "and c.session==session"),
    ("generation", "and c.generation!=epoch.generation", "and c.generation==epoch.generation"),
    ("stamp", "and c.stamp!=epoch.stamp", "and c.stamp==epoch.stamp"),
    ("owner", "if info.owner!=owner:", "if info.owner==owner:"),
    ("durable", "if cap.info.kind!=EA_DURABLE:", "if cap.info.kind==EA_DURABLE:"),
    ("table scan", "reads+=1\n\tif info.ticket", "reads+=owners.len\n\tif info.ticket"),
    ("expiry", "stamp>=4294967295", "stamp>=4294967294"),
    ("rotation", "epoch=ea_epoch()\n\treturn true", "epoch=epoch\n\treturn true"),
    ("inactive rectangle", "f.segment_count>3 and", "f.segment_count>=0 and"),
    ("safe edge", "not ea_nonnegative(e.top)", "not ea_finite(e.top)"),
    ("region fallback", "if region==4: return regions.e", "if region==4: return regions.d"),
    ('negative zero', 'or bits==0x8000000000000000', 'or bits==1'),
    ('observed validity', 'or b.ingress==0: return ea_absent()', ': return ea_absent()'),
]
failures = []
numbered=list(enumerate(mutants))
if os.environ.get('EA_PILOT'):
    path=scratch/'focused.lsrk'
    def pilot(code):
        path.write_text(code)
        lowered=subprocess.check_output([os.environ['LASER'],'lower-k',path])
        return subprocess.run([os.environ['EA_PILOT']],input=lowered,capture_output=True)
    pilot(source).check_returncode()
    pending=[]
    for i,(label,old,new) in numbered:
        # The variant's test functions have unique names. Do not run
        # unrelated tests or count a compile failure as a refusal.
        code=group.bundle(source,[(i,(label,old,new))])
        code=group.definition.sub(lambda m:'' if m[1].startswith('test_') and
            not m[1].startswith(f'test_ea_fault{i}_') else m[0],code)
        run=pilot(code)
        if run.returncode==1 and run.stderr.startswith(f'FAIL test_ea_fault{i}_'.encode()):
            print(label,run.stderr.decode().strip(),flush=True)
        else:
            pending.append((i,(label,old,new)))
    print(len(numbered)-len(pending),'refused by focused Pilot')
    numbered=pending
for i in range(0,len(numbered),12):
    failures.extend(group.check(scratch/'mutant.lsrk',source,numbered[i:i+12]))
assert not failures, failures
print(len(mutants),'mutations refused')
