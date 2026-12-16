"""Install the projections for verdicts, typed diagnostics and summaries."""

def delivery(replace,once):
    replace("Hosted::Replied(Verdict::OwnerGone) if reply_ticket","Hosted::ReplyCommitRefused", """
        Hosted::Replied(v) => match k::ses_cli_delivery(true,reply_ticket.is_some(),v as u32).unwrap() {
            0 => None,
            1 => {reply_refusal=Some((v,None));None},
            3 => return Err(reply_owner_refused(reply_ticket.unwrap(),Some(host))),
            4 => return Err(engine_refused("the answer",v)),
            _ => unreachable!(),
        },""")
    replace("match delivery.verdict {", "ids::SESSION_STALE_GENERATION,", """
        let v=delivery.verdict;
        let action=k::ses_cli_delivery(false,true,v as u32).unwrap();
        match action {
            0|1 => {
                let mut outcome=settle(client,from,Some(ticket))?;
                if action==1 {report_reply_refusal(&mut outcome,v,delivery.refusal.as_deref());}
                Ok(outcome)
            }
            2 => Err(record(""")
    once("Verdict::OwnerGone => Err(reply_owner_refused(ticket, None)),","3 => Err(reply_owner_refused(ticket,None)),")
    once('v => Err(engine_refused(&format!("answering {ticket}"), v)),',
         '4 => Err(engine_refused(&answering(ticket,action),v)), _ => unreachable!(),')
    once('format!("answering {ticket}: the session abandoned this release by restoring a checkpoint")','answering(ticket,action)')
    once('format!("answering {ticket}: the request\'s owner lease has changed")','answering(ticket,3)')
    once('format!("{} tests, {failed} failed", rows.len())',
         'render(|dst|k::ses_cli_summary(rows.len() as u64,failed,dst))')
    once('format!("{}: {sentence}", test.name)','detail(0,&test.name,sentence)')
    once('format!("{}: {why}", test.name)','detail(0,&test.name,why)')
    once('format!("{file}: {why}")','detail(0,&file,&why)')
    once('format!("the session failed: {message}")','detail(1,"",message)')
    once('format!("no node has test id `{test_id}`")','detail(3,test_id,"")')
    once('format!("no node has test id `{}`", target(r))','detail(3,target(r),"")')
    once('format!("{file}: the inspected source is unavailable; reopen the app")','detail(4,&file,"")')
    once('format!("{file}: the inspected range is unavailable; reopen the app")','detail(5,&file,"")')
