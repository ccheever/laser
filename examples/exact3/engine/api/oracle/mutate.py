"""Run independent source mutations against the same three-arm tests."""
import os
from pathlib import Path
import group

scratch = Path(os.environ['EA_BUILD'])
source = (scratch / 'api.lsrk').read_text()
source += Path('oracle/replay.lsrk').read_text() + (scratch/'small.lsrk').read_text()
mutants = [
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
    ("image size", "if row.revision==0 or row.revision>header.revision", "if row.revision==0 or row.revision>=header.revision"),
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
for i in range(0,len(mutants),12):
    failures.extend(group.check(scratch/'mutant.lsrk',source,numbered[i:i+12]))
assert not failures, failures
print(len(mutants),'mutations refused')
