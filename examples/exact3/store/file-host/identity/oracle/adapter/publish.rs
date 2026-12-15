    fn publish_ancestor(&self, path: &Path) -> Result<(), Refusal> {
        let mut namespace = None;
        let mut ancestor = None;
        let mut names = self.names();
        let mut staged = PathBuf::new();
        let mut leased = path.to_owned();
        let mut replies = Vec::new();
        let mut failure = None;
        loop {
            let op = crate::fh_calls::fh_publish_ancestor(&replies);
            match op {
                0 => return Ok(()),
                30 => return Err(damage("a marked staging directory is hidden by the final name; move the final directory aside before retrying")),
                31 => return Err(failure.unwrap()),
                _ => {}
            }
            let result = (|| -> Result<bool, Refusal> {
                match op {
                    1 => namespace = Some(Lease::namespace(path, false)?),
                    2 => return names.exists(path).map_err(host_error),
                    3 => return verified_marker(path, &mut names),
                    4 => return marked_stage(&publication_stage(path, &mut names)?, &mut names),
                    5 => return verified_file(&path.join(ANCESTOR_PUBLISHED), &mut names),
                    6 => staged = recovery_destination(path, &mut names)?,
                    7 => {
                        staged = publication_stage(path, &mut names)?;
                        leased = staged.clone();
                    }
                    8 => return names.exists(&leased).map_err(host_error),
                    9 => names.mkdir(&leased).map_err(host_error)?,
                    10 | 11 => ancestor = Some(claim_directory(&leased, &mut names)?),
                    12 => return Ok(staged == staging(path)?),
                    13 => names.read(&staged).map_err(host_error)?,
                    14 => {
                        let marked = verified_marker(&staged, &mut names)?;
                        staged_entries(fs::read_dir(&staged).map_err(host_error)?, marked)?;
                    }
                    15 => { verified_file(&leased.join(ANCESTOR_PUBLISHED), &mut names)?; }
                    16 => { mark_publication(&leased, &mut names)?; }
                    17 | 20 => names.rename(&path.to_owned(), &staged).map_err(host_error)?,
                    18 => names.rename(&staged, &path.to_owned()).map_err(host_error)?,
                    19 => names.directory(Lease::parent(path)).map_err(host_error)?,
                    21 => names.rename(&path.join(ANCESTOR_PENDING), &path.join(ANCESTOR_PUBLISHED)).map_err(host_error)?,
                    22 => names.directory(path).map_err(host_error)?,
                    _ => unreachable!(),
                }
                Ok(false)
            })();
            replies.push(match result {
                Ok(answer) => u8::from(answer),
                Err(err) => { failure.get_or_insert(err); 2 }
            });
        }
    }
