        let lines: Vec<_> = text.lines().collect();
        let mut scratch = Vec::new();
        let mut flags=Vec::with_capacity(lines.len());
        for &line in &lines {
            scratch.resize(line.len(),0);
            flags.push(k::lo_checks_privacy(line.as_bytes(),&mut scratch).unwrap());
        }
        let trailer_start=k::lo_checks_trailer_start(&flags).unwrap() as usize;
        for (index, line) in lines.iter().enumerate() {
            let identity=if commit && index>=trailer_start {
                k::lo_checks_author(line.as_bytes()).unwrap() as usize
            } else {0};
            let masked=if identity>0 {
                std::borrow::Cow::Owned(format!("Co-Authored-By: {}",&line[identity..]))
            } else {std::borrow::Cow::Borrowed(*line)};
            let line=masked.as_ref();
            let bits=if identity>0 {
                scratch.resize(line.len(),0);
                k::lo_checks_privacy(line.as_bytes(),&mut scratch).unwrap()
            } else {flags[index]};
            let legal=vendor && bits&2!=0;
            if bits&1!=0 {
                report.finding(file,index+1,"internal-host","scripts/gate check");
            }
