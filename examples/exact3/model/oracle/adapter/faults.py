"""Compile the 48 cfg(test) mutations into one separate test-only K module."""
from pathlib import Path
import os
import re
s = Path(os.environ['S'])
rust = (Path(os.environ['R'])/'src/engine.rs').read_text()
faults = re.findall(r'\w+',rust.split('enum Fault {')[1].split('}')[0])
src = (s/'model.lsrk').read_text().replace('pub fn ', 'fn ')
def edit(fn, old, new):
    global src
    a=src.index('fn model_'+fn+'(')
    b=src.find('\nfn ',a+1)
    if b<0:b=len(src)
    body=src[a:b]
    assert body.count(old)==1,(fn,old)
    src=src[:a]+body.replace(old,new)+src[b:]
def before(fn, anchor, new):
    edit(fn,anchor,new+'\n'+anchor)
def after(fn, anchor, new):
    edit(fn,anchor,anchor+'\n'+new)

before('session','\tvar start=as_u32(m[0])','\tm[41]=as_u64(app)')
edit('ticket_verdict','if v!=MODEL_ACCEPTED:', 'if v!=MODEL_ACCEPTED and !Owner:')
edit('ticket_verdict','if kind<2','if !Generation and kind<2')
edit('ticket_verdict','if m[MODEL_PAUSED]!=0:', 'if !Suspension and m[MODEL_PAUSED]!=0:')
edit('ticket_verdict','if m[c+1]==2','if !Subscription and m[c+1]==2')
edit('ticket_verdict','if ns!=m[MODEL_SESSION]', 'if !Session and ns!=m[MODEL_SESSION]')
edit('execute','if m[c+4]!=m[MODEL_SESSION]', 'if !Session and m[c+4]!=m[MODEL_SESSION]')
edit('turn','if m[MODEL_REFUSE]!=0:', 'if ?RefuseAll or m[MODEL_REFUSE]!=0:')
after('turn','\t\tm[MODEL_REFUSE]=0','''		if ?EarlyEffect or ?RefusedCapability or ?OutboxCheckpoint:
			var leak=model_ptr(m:, i: r+4)
			let oldbox=model_last(m:, head: MODEL_OUTBOX)
			let oldcaps=model_last(m:, head: MODEL_CAPS)
			while leak!=0:
				let issued=model_accept(edit m:, r:, e: model_ptr(m:, i: leak+1))
				leak=model_ptr(m:, i: leak)
			if ?RefusedCapability: m[oldbox]=0
			if ?OutboxCheckpoint: m[oldcaps]=0''')
edit('turn','m[cap+5]=1','if !OneShot: m[cap+5]=1')
edit('turn','if changed:','if changed or ?NoopRevision or (?NetRevision and m[r+3]!=0):')
after('turn','\tlet proposed=model_propose(edit m:, r:, owner:, action:, c:)','''	if ?ReadLedger and m[r+2]!=0:
		let readrow=model_ptr(m:, i: r+2)
		m[readrow+2]=m[readrow+2]+%1''')
before('turn','\tif changed or','''	if ?Evaluation and m[r+3]!=0:
		let first=model_ptr(m:, i: r+3)
		let altered=model_set(edit m:, head: MODEL_STATE, key: m[first+1], value: m[first+2]+%1, duplicate: 0)''')
before('turn','\t\tlet wrote193=', '''		if ?LostEffect: break
		if ?InlineAnswer:
			let altered=model_set(edit m:, head: MODEL_STATE, key: 0, value: model_value(m:, head: MODEL_STATE, key: 0)+%1, duplicate: 0)''')
edit('life','if m[p+5]!=4 and','if (m[p+5]!=4 or ?Revive) and')
before('life','\tvar link: u32=MODEL_QUEUE','\tif ?Cancellation: return MODEL_ACCEPTED')
edit('life','while m[link]!=0:', 'while m[link]!=0 and !KeepCancelledQueue:')
edit('execute','if v!=MODEL_OWNER_PAUSED:', 'if v!=MODEL_OWNER_PAUSED or ?PauseDropsQueue:')
edit('blocked','if not model_durable', 'if !PausedHeld and not model_durable')
edit('blocked','if m[e+3]==0:', 'if m[e+3]==0 or ?NetworkOrder:')
edit('ready','\t\t\tlink=h','''			if ?LostHeld:
				m[link]=m[h]
			else:
				link=h''')
edit('ready','if model_blocked(m:, op:, e:, h:):','if model_blocked(m:, op:, e:, h:) and not (?PrematureRecovery and m[MODEL_IMAGE]!=0):')
edit('restore','while p!=0:\n\t\tlet wrote104=', 'while p!=0 and !LostAck:\n\t\tlet wrote104=')
edit('restore','and m[q+8]==0:', 'and (m[q+8]==0 or (?DoubleDurable and m[q+8]==2)):')
edit('restore','\t\t\tm[a+5]=2\n\t\t\tm[a+6]=0\n\t\t\tm[a+7]=0','''			if !SupersededAttempt or model_find(m:, head: MODEL_HELD, key: op)==0:
				m[a+5]=2
				m[a+6]=0
				m[a+7]=0''')
edit('restore','if model_find(m:, head: MODEL_HELD, key: op)==0:', 'if !LostDurable and model_find(m:, head: MODEL_HELD, key: op)==0:')
edit('restore','if model_find(m:, head: MODEL_HELD, key: m[p+1])==0:', 'if !LostHeldRecovery and model_find(m:, head: MODEL_HELD, key: m[p+1])==0:')
edit('end','m[p+7]=0','if !EndBarrier: m[p+7]=0')
edit('deliver','let stale=v==MODEL_STALE_GENERATION','let stale=(!StaleBarrier and v==MODEL_STALE_GENERATION)')
after('deliver','\tlet drop=m[c+1]==5','''	if ?DropVerdict and drop and p!=0 and m[p+7]==0: return MODEL_CONSUMED
	if ?TerminalOutcome and drop and p!=0:
		let q=model_find(m:, head: MODEL_REQUESTS, key: m[p+4])
		if m[q+8]==2:
			m[q+8]=1
			m[p+5]=2
			return MODEL_DROPPED
	if ?DoorSpends and v==MODEL_SUSPENDED:
		m[p+5]=1
		m[p+7]=0''')
edit('deliver','if cause!=MODEL_ACCEPTED:', 'if cause!=MODEL_ACCEPTED and !RefusedKeeps:')
edit('deliver','m[q+8]=3','if !SilentSpend: m[q+8]=3')
edit('execute','if posted or m[MODEL_QUEUE]!=0 or m[MODEL_PAUSED]!=0:', '''if ?FullQueuePress and not posted and m[c+3]==5 and model_count(m:, head: MODEL_QUEUE)>=8: return MODEL_QUEUE_FULL
		if ?SuspendedPress and not posted and m[MODEL_PAUSED]!=0: return MODEL_SUSPENDED
		if posted or (m[MODEL_QUEUE]!=0 and !SyncOvertake) or m[MODEL_PAUSED]!=0:''')
before('execute','\t\treturn model_turn(edit m:, r:, owner:,','\t\tif ?Press and m[c+3]==5: m[c+4]=2')
edit('step','if model_sync(m:, c:) and', 'if !SyncOvertake and not (?FullQueuePress and m[c+3]==5 and model_count(m:, head: MODEL_QUEUE)>=8) and model_sync(m:, c:) and')
after('step','\tm[r+5]=as_u64(model_execute(edit m:, r:, c:))','''	if ?Record: m[c+1]=4
	if ?RestoreRecord and m[c+1]==15: m[c+1]=14''')
edit('execute','let wrote42=model_cancel_held(edit m:, id: 0, r:)','if !ReloadHeld:\n\t\t\tlet cancelled=model_cancel_held(edit m:, id: 0, r:)')
edit('cancel_held','if r!=0:', 'if r!=0 and !ReloadCancellationRecord:')
edit('issue','\tm[q+2]=m[MODEL_TURN]','''	if (!HeldIssueTurn or m[q+6]!=0) and (!RestoreIssueTurn or m[q+6]==0):
		m[q+2]=m[MODEL_TURN]''')
edit('adopt','m[p+2]=m[MODEL_TURN]','if !RestoreIssueTurn: m[p+2]=m[MODEL_TURN]')
before('session','\tif mode==0:','''	if mode==0 and (?UnrecordedCreate or ?HistoryRecord):
		var link: u32=MODEL_HISTORY
		var index: u64=0
		while m[link]!=0:
			let rec=model_ptr(m:, i: link)
			let cmd=model_ptr(m:, i: rec+1)
			if (?HistoryRecord and rec==model_ptr(m:, i: MODEL_HISTORY) and m[rec]!=0 and m[42]==0) or (?UnrecordedCreate and m[cmd+1]==8):
				m[link]=m[rec]
				m[42]=1
			else:
				m[rec+12]=index
				index+=1
				link=rec''')
for n,fault in sorted(enumerate(faults,1),key=lambda x:-len(x[1])):
    assert '?'+fault in src or '!'+fault in src, fault
    src=src.replace('?'+fault,'m[41]=='+str(n)).replace('!'+fault,'m[41]!='+str(n))
src=src.replace('pub fn ', 'fn ').replace('fn model_session(', 'pub fn model_fault_session(')
(s/'faults.lsrk').write_text(src)
