use crate::at_bridge as aw;

struct DirWatch {
    owner: aw::AtDirWatch,
    entries: Vec<(PathBuf, aw::AtWatchedDir)>,
    symlinks: Vec<(PathBuf, PathBuf, aw::AtWatchedSymlink)>,
}

impl Default for DirWatch {
    fn default() -> Self {
        #[cfg(target_os = "macos")]
        let platform = 1;
        #[cfg(target_os = "linux")]
        let platform = 2;
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        let platform = 0;
        Self {
            owner: aw::at_dir_watch_new(platform, 0, 1).unwrap(),
            entries: Vec::new(),
            symlinks: Vec::new(),
        }
    }
}

impl Drop for DirWatch {
    fn drop(&mut self) {
        let handles: Vec<_> = self.entries.iter().map(|(_, e)| e.token).collect();
        while let Ok(fd) = aw::at_dir_watch_close(&mut self.owner, &handles) {
            if fd == u32::MAX { break; }
            unsafe { libc::close(fd as i32); }
        }
    }
}

fn at_watch_bytes(p: &Path) -> &[u8] { p.as_os_str().as_encoded_bytes() }

impl DirWatch {
    fn watch_symlink(&mut self, path: &Path) -> std::io::Result<()> {
        self.register(path, true)
    }

    fn watch(&mut self, path: &Path) -> std::io::Result<()> {
        self.register(path, false)
    }

    // The same K cursor stops at the first match in a borrowed list.
    fn scan(count: usize, mut observe: impl FnMut(usize) -> bool) -> bool {
        let mut cursor = [0];
        let mut phase = 0;
        let mut found = false;
        loop {
            phase = aw::at_watch_next(phase, count.try_into().unwrap(), 0, found, &mut cursor).unwrap();
            match phase {
                1 => found = observe(cursor[0] as usize),
                3 => return true,
                5 => return false,
                _ => unreachable!("invalid watch lookup"),
            }
        }
    }

    fn register(&mut self, path: &Path, link: bool) -> std::io::Result<()> {
        use std::os::unix::fs::MetadataExt;
        let same = |p: &Path| aw::at_watch_equal(at_watch_bytes(path), at_watch_bytes(p)).unwrap();
        let seen = if link {
            Self::scan(self.symlinks.len(), |i| same(&self.symlinks[i].0))
        } else {
            Self::scan(self.entries.len(), |i| same(&self.entries[i].0))
        };
        let mut phase = 0;
        let mut error = None;
        let mut meta = None;
        let mut target = None;
        let mut c_path = None;
        let mut token = -1i32;
        loop {
            let action = aw::at_watch_install(phase, self.owner.platform, link, seen,
                self.owner.queue != u32::MAX, error.is_none()).unwrap();
            phase = action;
            let result = match action {
                1 => return Ok(()),
                2 => fs::symlink_metadata(path).map(|m| meta = Some(m)),
                3 => fs::read_link(path).map(|p| target = Some(p)),
                4 => fs::metadata(path).map(|m| meta = Some(m)),
                #[cfg(target_os = "macos")]
                5 => self.attach(unsafe { libc::kqueue() }),
                #[cfg(target_os = "macos")]
                6 => {
                    unsafe { libc::fcntl(self.owner.queue as i32, libc::F_SETFD, libc::FD_CLOEXEC); }
                    Ok(())
                }
                #[cfg(target_os = "linux")]
                7 => self.attach(unsafe { libc::inotify_init1(libc::IN_NONBLOCK | libc::IN_CLOEXEC) }),
                8 => std::ffi::CString::new(at_watch_bytes(path)).map(|c| c_path = Some(c))
                    .map_err(|_| std::io::ErrorKind::InvalidInput.into()),
                #[cfg(target_os = "macos")]
                9 => {
                    token = unsafe { libc::open(c_path.as_ref().unwrap().as_ptr(),
                        libc::O_EVTONLY | libc::O_DIRECTORY | libc::O_CLOEXEC) };
                    Self::rc(token)
                }
                #[cfg(target_os = "macos")]
                10 => {
                    let change = libc::kevent {
                        ident: token as usize,
                        filter: libc::EVFILT_VNODE,
                        flags: libc::EV_ADD | libc::EV_CLEAR,
                        fflags: libc::NOTE_DELETE | libc::NOTE_RENAME | libc::NOTE_REVOKE,
                        data: 0,
                        udata: std::ptr::null_mut(),
                    };
                    Self::rc(unsafe { libc::kevent(self.owner.queue as i32, &change, 1,
                        std::ptr::null_mut(), 0, std::ptr::null()) })
                }
                #[cfg(target_os = "linux")]
                11 => {
                    token = unsafe { libc::inotify_add_watch(self.owner.queue as i32,
                        c_path.as_ref().unwrap().as_ptr(), libc::IN_MOVE_SELF | libc::IN_DELETE_SELF) };
                    Self::rc(token)
                }
                12 => {
                    unsafe { libc::close(token); }
                    continue;
                }
                13 => {
                    let m = meta.unwrap();
                    let index = self.symlinks.len() as u32;
                    let saved = aw::at_watched_link_new(index, m.dev(), m.ino(), m.ctime(), m.ctime_nsec(), index).unwrap();
                    self.symlinks.push((path.to_owned(), target.unwrap(), saved));
                    return Ok(());
                }
                14 => {
                    let m = meta.unwrap();
                    let saved = aw::at_watched_dir_new(self.entries.len() as u32, token as u32, m.dev(), m.ino()).unwrap();
                    self.entries.push((path.to_owned(), saved));
                    return Ok(());
                }
                15 => return Err(error.unwrap()),
                16 => {
                    let mut bytes = [0u8; 64];
                    let n = aw::at_watch_message(&mut bytes).unwrap();
                    let msg = std::str::from_utf8(&bytes[..n as usize]).unwrap().to_owned();
                    return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, msg));
                }
                _ => unreachable!("invalid watch registration"),
            };
            error = result.err();
        }
    }

    fn rc(value: i32) -> std::io::Result<()> {
        if value < 0 { Err(std::io::Error::last_os_error()) } else { Ok(()) }
    }

    fn attach(&mut self, fd: i32) -> std::io::Result<()> {
        Self::rc(fd)?;
        assert!(aw::at_dir_watch_attach(&mut self.owner, fd as u32).unwrap());
        Ok(())
    }

    fn mark(&mut self, token: u32, mask: u32) {
        Self::scan(self.entries.len(), |i| {
            aw::at_watch_event(self.owner.platform, mask, token, &mut self.entries[i].1).unwrap()
        });
    }

    #[cfg(any(target_os = "macos", target_os = "linux"))]
    fn poll(&mut self) -> std::io::Result<()> {
        if self.owner.queue == u32::MAX { return Ok(()); }
        #[cfg(target_os = "macos")]
        let mut events = [unsafe { std::mem::zeroed::<libc::kevent>() }; 8];
        #[cfg(target_os = "linux")]
        let mut buf = [0u8; 4096];
        loop {
            #[cfg(target_os = "macos")]
            let n = unsafe {
                let timeout = libc::timespec { tv_sec: 0, tv_nsec: 0 };
                libc::kevent(self.owner.queue as i32, std::ptr::null(), 0, events.as_mut_ptr(),
                    events.len() as i32, &timeout)
            };
            #[cfg(target_os = "linux")]
            let n = unsafe { libc::read(self.owner.queue as i32, buf.as_mut_ptr().cast(), buf.len()) };
            let error = (n < 0).then(std::io::Error::last_os_error);
            let code = error.as_ref().and_then(|e| e.raw_os_error()).unwrap_or(0);
            match aw::at_dir_watch_poll(&self.owner, code, n.max(0) as u32).unwrap() {
                0 => return Ok(()),
                1 => continue,
                2 => {
                    #[cfg(target_os = "macos")]
                    for event in &events[..n as usize] {
                        self.mark(event.ident as u32, 0);
                    }
                    #[cfg(target_os = "linux")]
                    {
                        let mut offset = 0;
                        let header = std::mem::size_of::<libc::inotify_event>();
                        while offset + header <= n as usize {
                            let e = unsafe { std::ptr::read_unaligned(buf.as_ptr().add(offset).cast::<libc::inotify_event>()) };
                            self.mark(e.wd as u32, e.mask);
                            offset += header + e.len as usize;
                        }
                    }
                }
                3 => return Err(error.unwrap()),
                _ => unreachable!("invalid watch poll"),
            }
        }
    }

    fn first_changed(&mut self) -> std::io::Result<Option<PathBuf>> {
        use std::os::unix::fs::MetadataExt;
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        self.poll()?;
        let mut cursor = [0];
        let mut phase = 0;
        let mut changed = false;
        loop {
            let next = aw::at_watch_next(phase, self.entries.len() as u32, self.symlinks.len() as u32,
                                         changed, &mut cursor).unwrap();
            phase = next;
            let index = cursor[0] as usize;
            changed = match next {
                1 => {
                    let (path, row) = &self.entries[index];
                    let meta = if aw::at_watch_stat(row).unwrap() { fs::metadata(path).ok() } else { None };
                    let (dev, ino) = meta.as_ref().map(|m| (m.dev(), m.ino())).unwrap_or_default();
                    aw::at_watched_dir_changed(row, meta.is_some(), dev, ino).unwrap()
                }
                2 => {
                    let (path, saved, row) = &self.symlinks[index];
                    let meta = fs::symlink_metadata(path).ok();
                    let target = fs::read_link(path).ok();
                    let after = meta.as_ref().map(|m| aw::at_watched_link_new(row.path, m.dev(), m.ino(),
                        m.ctime(), m.ctime_nsec(), row.target).unwrap()).unwrap_or_default();
                    aw::at_watch_target(row, &after, meta.is_some(), meta.is_some_and(|m| m.file_type().is_symlink()),
                        target.is_some(), at_watch_bytes(saved), target.as_deref().map(at_watch_bytes).unwrap_or(&[])).unwrap()
                }
                3 => return Ok(Some(self.entries[index].0.clone())),
                4 => return Ok(Some(self.symlinks[index].0.clone())),
                5 => return Ok(None),
                _ => unreachable!("invalid watch cursor"),
            };
        }
    }
}
