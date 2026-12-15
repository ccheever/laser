            }
            let info=&mut self.infos[i];
            info.widest=(summary[3]!=u32::MAX as u64).then_some(summary[3] as usize);
            if summary[5]!=0 {
