"""Compile private pure functions verbatim with their original dependency types."""
def generate(ex):
    src=ex.parent/'src'
    def section(name,start,stop=None):
        text=(src/(name+'.rs')).read_text()
        pos=text.index(start)
        return text[pos:] if stop is None else text[pos:text.index(stop,pos)]
    text='''use exact_collection_api::*;
use exact_collection_api::origin::*;
use super::vector;
'''
    text+=section('coverage','#[derive(Clone, Copy)]','#[derive(Clone)]')
    text+=section('window/run','const ROW_CAP','const LEAD')
    text+=section('window/run','fn trim(')
    text+=section('origin/records','pub(super) fn encode_head','pub(super) fn catalog')
    text+=section('origin/records','fn shape_reads_whole','/// What a point')
    text+=section('served_page','const PAGED_HEAD','#[inline')
    text+=section('served_page','fn paged_head','/// A whole-collection')
    text+='use exact_collection_api::ordered::Map; use exact_store_api::{ENTRY_HEADER_BYTES,MAX_BATCH_BYTES};'
    text+=section('point','pub(crate) struct Writes','pub(crate) fn source_records')+'}'+section('point','fn oversize','pub(crate) struct Point')
    job=section('reclaim/job','use crate::')
    (ex/'job.inc').write_text(job+open('oracle/jobs.rs').read()+open('oracle/job_index.rs').read())
    logic=section("reclaim","let mut strict = plan.complete","        Ok(!self.jobs.is_empty())")
    cut=section("reclaim","let (_, version) = split_version(&key)?;","\n            }\n        };")
    code=open("oracle/reclaim.rs").read().replace("/*commit*/",logic).replace("/*find*/",cut)
    decision=open('oracle/decisions.rs').read()
    for marker,file,start,end in [
        ('credit','window/mod','let superseded = generation != active.generation;', '        let pending = (active.refresh'),
        ('near','window/read','let nearer = |cut:', '        let mut next = boundary'),
        ('project','window/origin','let short = positions.len()', '        (links.read)'),
        ('bounds','window/origin','let at = [family.as_slice()', '    let mut positions'),
        ('edit','origin','if edit.collection != origin.collection.id', '        let successor = OriginHead'),
        ('offer','pages','if !position.order.starts_with','            let old = point::gather'),
        ('omit','pages','row.stamp <= capture && order == current',' {\n')]:
        decision=decision.replace('omit_marker!()' if marker=='omit' else '/*'+marker+'*/', section(file,start,end))
    (ex/'private.inc').write_text(text+open('oracle/private.rs').read()+code+decision)
    changes=open('oracle/diff.rs').read().replace('/*diff*/',section('window/change','pub(super) fn diff')).replace('/*packet*/',open('oracle/packet.rs').read())
    with (ex/'private.inc').open('a') as f: f.write(changes)
    (ex/'tickets.inc').write_text(section('tickets','use crate::coverage','#[cfg(test)]')+open('oracle/tickets.rs').read())
    (ex/'covers.inc').write_text('impl SpanKeys {'+section('coverage','    pub(crate) fn covers','fn prefix_key'))
    probe='use super::vector; use std::time::Duration;use exact_store_api::Batch;'
    probe+=section('../probe/rows','use exact_collection_api')
    probe+=section('../probe/store','pub(super) enum Backend','pub(super) enum Operation')
    probe+=section('../probe/drive','fn token','fn page')
    probe+=section('../probe/output','pub(super) fn ns','pub(super) fn event')
    probe+=section('../probe/store','#[derive(Clone, Copy, Debug, Default','#[derive(Clone, Copy, Debug)]')
    for marker,file,start,end in [
        ('id','drive','let id = ((index * width','                let version ='),
        ('asked','store','fn ask(&self','    pub fn take_io'),
        ('totals','output','self.given.puts +=','        count_io('),
        ('first','output','while first + 1 < worker.len()','        fields.push')]:
        probe+=('\n' if marker!='id' else '\n'+open('oracle/probe.rs').read())
        probe=probe.replace('/*'+marker+'*/',section('../probe/'+file,start,end))
    (ex/'probe.inc').write_text(probe)
    (ex/'primary.inc').write_text(open('oracle/primary.rs').read()+open('oracle/frame.rs').read()+open('oracle/adapter/frame.rs').read()+open('oracle/adapter/record_loan.rs').read())
    (ex/'positions.inc').write_text(open('oracle/ordered.rs').read()+open('oracle/adapter/spec.rs').read()+open('oracle/adapter/record_loan.rs').read())
    visits=section('storage','const ORDER:', 'pub fn primary_key(')+section('storage','pub(crate) fn visit_order(')
    (ex/'visits.inc').write_text(open('oracle/visits.rs').read().replace('/*storage*/',visits))
    (ex/'layout.inc').write_text(open('oracle/layout.rs').read())
    (ex/'recovery.inc').write_text(open('oracle/recovery.rs').read())
    (ex/'stage.inc').write_text(open('oracle/stage.rs').read()+open('oracle/adapter/record_loan.rs').read()+open('oracle/adapter/origin_loan.rs').read().split('\n',1)[1])
    with (ex/'stage.inc').open('a') as f:
        f.write(section('origin/records','pub(crate) fn check_primary')+section('origin','pub(crate) fn store_reason'))
    pages=section('served_page','const PAGED_HEAD','    pub fn attach<S: Store>')
    pages+=section('served_page','    pub fn prepare_open','impl<\'a> PreparedPages')
    pages+=section('served_page',"fn apart_fields<'a>")
    (ex/'page.inc').write_text(pages+open('oracle/page.rs').read())
    ops=open('oracle/page_ops.rs').read()
    for key,start,stop in [
        ('attempt','let (fresh, retired) = match load', '        let engine = &self.owner.engine;'),
        ('commit','let staged = self.staged.ok_or', '        writes.put(head_key'),
        ('reclaim','let Some((batch, part)) = self.engine.fence(slice)?','\n    }\n}'),
        ('rank','let rank = match old.as_ref()', '            row.fields[slot]')]:
        ops=ops.replace('/*'+key+'*/',section('served_page',start,stop))
    (ex/'ops.inc').write_text(ops)
    (ex/'ops.inc').write_text((ex/'ops.inc').read_text()+section('served_page',"fn apart_fields<'a>"))
    session=open('oracle/page_session.rs').read()
    for tag,start,stop in [('authority','    fn check_authority(','    pub fn page('),('read','    pub fn read(&self, demand:', '    pub fn store('),('publish','self.owner.reclaim_owed |= staged.retires;', '\n    }'),('receipt','receipt == Some(next.receipt())','\n')]:
        session=session.replace('/*'+tag+'*/',section('served_page',start,stop).replace('self.owner.reclaim_owed','self.reclaim_owed'))
    (ex/'session.inc').write_text(session)
    (ex/'points.inc').write_text(section('point','use crate::')+open('oracle/adapter/record_loan.rs').read()+open('oracle/points.rs').read())
    snippet=section('pages','let newer_live = match old', '                writes.row_payload(row)?').rstrip()
    assert snippet.endswith('{')
    (ex/'batch.inc').write_text(open('oracle/batch.rs').read().replace('/*protect*/',snippet[:-1])+open('oracle/adapter/record_loan.rs').read().split('    pub(crate) fn row(')[0]+'}\n')
    marks=section('coverage','#[derive(Clone, Copy)]','#[derive(Clone)]')+section('coverage','impl SpanKeys {')
    (ex/'marks.inc').write_text(marks+open('oracle/marks.rs').read()+open('oracle/adapter/record_loan.rs').read().split('    pub(crate) fn row(')[0]+'}\n')
    planner=section('reclaim','struct Slice {','fn deletions(')
    (ex/'reap.inc').write_text(planner+open('oracle/reap.rs').read())
    notice=open('oracle/notice.rs').read().replace('/*record*/',section('window/change','pub(super) struct Point','pub(super) fn diff'))
    (ex/'notice.inc').write_text(notice+open('oracle/adapter/record_loan.rs').read().split('    pub(crate) fn row(')[0]+'}\n')
    lease=open('oracle/lease.rs').read()
    for marker,start,stop in [('lease','struct Lease {','impl<S: Store>'),('open','    pub fn open_for(', '    pub fn move_to'),('move','    pub fn move_to(', '    /// Reads the accepted'),('credit','    /// Delivers pending','    fn prepare_view('),('issue','impl Lease {',None)]:
        lease=lease.replace('/*'+marker+'*/',section('window/mod',start,stop))
    (ex/'lease.inc').write_text(lease)
    scan=open('oracle/reader.rs').read().replace('/*scan*/',section('window/read','    pub fn scan(', '    fn gap('))
    (ex/'reader.inc').write_text(scan+open('oracle/adapter/record_loan.rs').read())
    build=open('oracle/run.rs').read()
    for marker,start,stop in [('view','const ROW_CAP','type Slot'),('aim','let amounts = [demand.before','        if let Some(view) = cached.filter'),('sizes','let visible = [0, 1].map', '    let mut bodies = reader.gather'),('near','fn near(', 'fn seek(')]:
        build=build.replace('/*'+marker+'*/',section('window/run',start,stop))
    (ex/'run.inc').write_text(build+open('oracle/adapter/record_loan.rs').read())
