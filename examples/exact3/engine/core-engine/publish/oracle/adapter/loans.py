"""Bind engine-owned slots only in the test overlay. Leave test sources intact."""
import os
from .install import part, section, replace

def patch_loan(name,s):
    if name=='state':
        if not os.environ.get('CE_ABI'):
            field='covered_headers: alloc::collections::BTreeSet<exact_core::SlotId>'
            assert s.count(field)==1
            s=s.replace(field,'covered_headers: HeaderStore')+'\n'+part('headers')
        s=s.replace('    pub(super) row_pairs: Option<RowPairConfig>,','    pub(super) loans: Loans,')
        s=s.replace('    #[cfg(not(target_os = "android"))]\n    pub(super) loans:', '    pub(super) loans:')
        s=s.replace('            #[cfg(not(target_os = "android"))]\n            row_pairs: None,','            loans: Loans::new(generation),')
        for label,ty,flag in [('pending','PendingHostCommand','false'),('resolved','HostCommand','true')]:
            s=s.replace(f'{label}_host_commands: Vec<{ty}>',f'{label}_host_commands: Commands<{ty},{flag}>')
            s=s.replace(f'{label}_host_commands: Vec::new()',f'{label}_host_commands: Default::default()')
        s=s.replace('    #[cfg(not(exact_core_no_std))]\n    pub(super) in_flight_host_commands: Option<(exact_scene::Acknowledgement, Vec<HostCommand>)>,','')
        s=s.replace('            #[cfg(not(exact_core_no_std))]\n            in_flight_host_commands: None,','')
        s=s.replace('            in_flight_host_commands: None,','')
        return s+'\n'+part('services')
    if name=='covered':
        return section(s,'#[derive(Default)]\npub(super) struct Covered','/// The nodes of the entries',part('cache'))
    if name=='submit':
        s=s.replace('pub refused: Vec<u64>', 'pub refused: Refusals').replace('refused: Vec::new()', 'refused: Refusals(core::cell::RefCell::new(crate::state::session()))')
        s=s.replace('self.receiver.refused.binary_search(&revision).is_ok()', 'self.receiver.refused.contains(revision)')
        s=section(s,'                && self\n                    .receiver\n                    .refused','                && scene.item(t.node)', '                && !self.receiver.refused.contains(target.revision)')
        return s+'\n'+part('refusals')
    if name=='input':
        s=s.replace('core::mem::take(&mut self.window.resolved_host_commands)','self.window.resolved_host_commands.take(None,false)')
        return section(s,'        let mut out = match self.window.in_flight_host_commands.take()', '\n    }','        self.window.resolved_host_commands.take(Some(shown),false)')
    if name in ['host_commands','terminal_companion']:
        return s.replace('core::mem::take(&mut self.window.pending_host_commands)','self.window.pending_host_commands.resolve()')
    if name=='dialogs':
        s=s.replace('in_flight: Option<(Acknowledgement, Vec<DialogCommand>)>', 'in_flight: Vec<DialogCommand>,\n    flight: Option<publish_k::view::host::Session>')
        s=s.replace('self.in_flight = None;', 'self.in_flight.clear(); self.flight=None;')
        s=s.replace('self.view.dialogs.in_flight = Some((ack, commands));','''let d=&mut self.view.dialogs;
            assert!(d.flight.get_or_insert_with(crate::state::session).bind_dialog(0,ack.session,
                ack.generation,ack.revision,commands.len().try_into().unwrap()).unwrap());
            d.in_flight=commands;''')
        s=s.replace('d.in_flight.as_ref().map_or(&[][..], |(_, c)| c)','&d.in_flight')
        s=replace(s,'clear_dialog_flight','''        self.view.dialogs.consume(shown);''')
        s=section(s,'        let commands = match self.view.dialogs.in_flight.take()', '        Ok(commands)', '        let commands=self.view.dialogs.consume(shown);')
        return s+'''
impl DialogState {
    fn consume(&mut self,a:Acknowledgement)->Vec<DialogCommand>{
        let n=self.flight.as_mut().map_or(0,|k|k.ack_dialog(0,a.session,a.generation,a.revision).unwrap());
        self.in_flight.drain(..n as usize).collect()
    }
}
'''
    if name=='routing':
        return section(s,'    #[cfg(exact_native)]\n    let mut modal_group_counts:', '    Some((url, entries))',part('route_rows'))
    raise ValueError(name)

def publish_loans(s):
    # Gate each installation on the result of the actual encoder, including
    # an Ok(None) update. A later presentation refusal is a separate event.
    s=s.replace('let row_pairs = self.view.row_pairs;', 'let row_pairs = self.view.loans.collector(true);')
    s=s.replace('self.view.row_pairs.is_some()', 'self.view.loans.collector(false).is_some()')
    for site,kind,p,prior in [
        ('self.view.scene.make(held, &projection.tables)',0,'&projection','self.view.last.is_some()'),
        ('self.view.scene.walked_from(base, tables)',0,'&projection','self.view.last.is_some()'),
        ('self.view.scene.change(&last.tables.roots, change)',2,'last','true'),
        ('self.view.scene.change(&last.tables.roots, change)',1,'last','true')]:
        old=site+'?'
        assert old in s
        s=s.replace(old,'''{
                let id=self.view.loans.offer(self.view.generation,KIND,PRIOR,PROJ);
                let encoded=ENCODE;
                self.view.loans.accept(id,encoded)?
            }'''.replace('KIND',str(kind)).replace('PRIOR',prior).replace('PROJ',p).replace('ENCODE',site),1)
    for token,kind in [('return self.finish_native_delta(next);',1),('self.view.numbers = numbers;',2)]:
        pos=s.index('let next = self.view.scene.publish_projected_delta(')
        stop=s.index(token,pos)
        end=s.rindex(')?;',pos,stop)
        s=s[:pos]+f'''let id=self.view.loans.offer(self.view.generation,{kind},true,last);
                    let encoded = '''+s[pos+len('let next = '):end]+''');
                    let next=self.view.loans.accept(id,encoded)?;'''+s[end+3:]
    return s
