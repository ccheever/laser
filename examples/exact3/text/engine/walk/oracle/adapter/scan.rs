        let action=classify_candidate(p,start,end,b,used,width,q[4]!=0||q[9]!=0,fits_line);
        let tag=match action{
            CandidateAction::Skip=>0,CandidateAction::Stop=>1,
            CandidateAction::Push{emergency,stop,wrap_newline}=>2+4*emergency as u32+8*stop as u32+16*wrap_newline as u32
        };
        match engine_k::te_scan_choice(&mut q,tag,i.try_into().unwrap(),end.try_into().unwrap(),used).unwrap(){
            0=>continue,
            1=>return ScanSummary{last_idx:q[1]as usize,last_end:q[2]as usize,last_used:f64::from_bits(q[3]),choice_count:q[4]as usize,has_earlier:q[0]!=0,wrap_newline:q[11]!=0},
            _=>panic!("at least one break candidate"),
        }
    }
}
