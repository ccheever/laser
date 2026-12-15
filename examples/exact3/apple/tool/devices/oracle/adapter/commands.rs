use crate::interactive::command_args;

fn xcrun_args(buf: &[u8], n: u32) -> Result<Vec<String>> {
    Ok(strings(&command_args(buf, n)?))
}

impl Simulator {
    fn install_bundle(&self, bundle: &std::path::Path) -> Result<()> {
        let path = bundle.to_str().ok_or("bundle path is not UTF-8")?;
        let mut d = vec![0; self.id.len() + path.len() + 64];
        let n =
            device_ffi::at_simulator_install(self.id.as_bytes(), path.as_bytes(), &mut d).unwrap();
        sdk_tool("xcrun", &xcrun_args(&d, n)?).map(drop)
    }

    pub fn documents(&self, product: &Product) -> Result<PathBuf> {
        let mut d = vec![0; self.id.len() + product.identifier.len() + 64];
        let n = device_ffi::at_simulator_documents(
            self.id.as_bytes(),
            product.identifier.as_bytes(),
            &mut d,
        )
        .unwrap();
        Ok(PathBuf::from(sdk_tool("xcrun", &xcrun_args(&d, n)?)?).join("Documents"))
    }

    pub fn content_size(&self, category: &str) -> Result<()> {
        let mut d = vec![0; self.id.len() + category.len() + 64];
        let n =
            device_ffi::at_simulator_content_size(self.id.as_bytes(), category.as_bytes(), &mut d)
                .unwrap();
        sdk_tool("xcrun", &xcrun_args(&d, n)?).map(drop)
    }

    pub fn open_url(&self, url: &str) -> Result<()> {
        let mut d = vec![0; self.id.len() + url.len() + 64];
        let n =
            device_ffi::at_simulator_open_url(self.id.as_bytes(), url.as_bytes(), &mut d).unwrap();
        run("xcrun", &xcrun_args(&d, n)?).map(drop)
    }

    pub fn screenshot(&self, name: &str) -> Result<PathBuf> {
        let path = root().join("target/skelios/evidence").join(name);
        let rendered = path.display().to_string();
        let mut d = vec![0; self.id.len() + rendered.len() + 64];
        let n =
            device_ffi::at_simulator_screenshot(self.id.as_bytes(), rendered.as_bytes(), &mut d)
                .unwrap();
        sdk_tool("xcrun", &xcrun_args(&d, n)?)?;
        Ok(path)
    }

    fn checkpoint_name(name: &str, which: u32) -> Result<String> {
        let mut d = vec![0; name.len() + 8];
        let n = device_ffi::at_simulator_tree(name.as_bytes(), which, &mut d).unwrap();
        let text = d.get(..n as usize).ok_or("invalid checkpoint name")?;
        Ok(std::str::from_utf8(text).unwrap().to_string())
    }

    pub fn launch(
        &mut self,
        product: &Product,
        name: &str,
        arguments: &[&str],
    ) -> Result<(Value, i32)> {
        let documents = self.documents(product)?;
        for i in 0..3 {
            let stale = documents.join(Self::checkpoint_name(name, i)?);
            if stale.exists() {
                fs::remove_file(stale).map_err(|e| e.to_string())?;
            }
        }
        let pid = self.start_args(product, arguments, Some(name))?;
        Ok((self.tree(product, name, pid)?, pid))
    }

    pub fn free_first(&self, product: &Product, name: &str) -> Result<()> {
        let path = self
            .documents(product)?
            .join(Self::checkpoint_name(name, 2)?);
        fs::write(&path, b"").map_err(|e| format!("write {}: {e}", path.display()).into())
    }

    pub fn tree(&self, product: &Product, name: &str, pid: i32) -> Result<Value> {
        self.tree_in(&self.documents(product)?, name, pid)
    }

    pub fn tree_in(&self, documents: &std::path::Path, name: &str, pid: i32) -> Result<Value> {
        let path = documents.join(name);
        let out = root().join("target/skelios/evidence");
        let start = Instant::now();
        let mut job = [0; 21];
        let mut done = Vec::new();
        let mut bytes = Vec::new();
        let mut error = [0; 512];
        let mut io_error = None;
        loop {
            let now = start.elapsed().as_nanos().try_into().unwrap();
            assert_eq!(
                device_ffi::at_simulator_tree_in(&mut job, &done, &bytes, now, &mut error).unwrap(),
                0
            );
            if job[8] != 0 {
                return match job[4] {
                    0 => serde_json::from_slice(&bytes).map_err(|e| e.to_string().into()),
                    1 => Err(Failure::finding(
                        format!("PID {pid} wrote no {name} within 30 s; inspect its simulator log"),
                        SUITE,
                    )),
                    3 => Err(std::str::from_utf8(&error[..job[20] as usize])
                        .unwrap()
                        .to_owned()
                        .into()),
                    _ => Err(io_error.unwrap()),
                };
            }
            done = job[9..13].to_vec();
            done.resize(8, 0);
            let result = match job[2] {
                1 => fs::read(&path).map(|data| {
                    bytes = data;
                    done[6] = 1;
                    done[7] = bytes.len() as u64;
                }),
                2 => Ok(std::thread::sleep(Duration::from_nanos(job[15]))),
                3 => fs::create_dir_all(&out),
                4 => fs::write(out.join(name), &bytes[..job[15] as usize]),
                _ => unreachable!(),
            };
            if let Err(e) = result {
                io_error = Some(e.to_string().into());
                done[5] = 4;
            }
        }
    }
}

impl Simulator {
    pub fn install(&self, product: &Product) -> Result<()> {
        self.install_bundle(&product.bundle)?;
        let mut bundles = self
            .bundles
            .lock()
            .map_err(|_| "simulator bundle list was interrupted")?;
        let normalized = |p: &std::path::Path| {
            p.components()
                .collect::<PathBuf>()
                .into_os_string()
                .into_encoded_bytes()
        };
        let mut paths = Vec::new();
        for path in bundles.iter() {
            let data = normalized(path);
            paths.extend_from_slice(&u32::try_from(data.len()).unwrap().to_le_bytes());
            paths.extend_from_slice(&data);
        }
        let index =
            device_ffi::at_simulator_bundle(&paths, &normalized(&product.bundle)).unwrap() as usize;
        if index == bundles.len() {
            bundles.push(product.bundle.clone());
        }
        Ok(())
    }
}

fn wait_for_filter(events: Events) -> Result<Events> {
    let start = Instant::now();
    loop {
        let ns = device_ffi::at_events_filter_wait(start.elapsed().as_nanos().try_into().unwrap())
            .unwrap();
        let line = events.lines.recv_timeout(Duration::from_nanos(ns));
        match device_ffi::at_events_filter(
            line.as_deref().unwrap_or_default().as_bytes(),
            line.is_ok(),
        )
        .unwrap()
        {
            0 => return Ok(events),
            1 => continue,
            _ => {
                return Err(Failure::environment(
                    "the simulator's log stream did not start filtering within 15 s",
                ))
            }
        }
    }
}
