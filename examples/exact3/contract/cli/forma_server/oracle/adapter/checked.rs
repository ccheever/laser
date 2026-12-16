            let kinds=params.iter().map(|p|p.param.kind.as_str()).collect::<Vec<_>>();
            let mut line=[0;160];
            let n=crate::fs_ffi::cli_fs_counted(&packet(0,0,&kinds),folding.tokens.len() as u64,
                folding.design.axes.len() as u64,folding.tuples as u64,&mut line).unwrap();
            print!("{}{}",path.display(),std::str::from_utf8(&line[..usize::try_from(n).unwrap()]).unwrap());
