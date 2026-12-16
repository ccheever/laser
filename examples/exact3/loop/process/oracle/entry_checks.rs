// The same witnesses run on the untouched bodies and the adapter.
// A bypass trial runs only its own witness, in a fresh test process.
#[test]
fn lo_entry_witness() {
    use std::os::unix::process::CommandExt;
    let root=tempfile::tempdir().unwrap();
    let dir=root.path();
    let only=std::env::var("LO_SKIP_ENTRY").unwrap_or_default();
    let enabled=|name:&str|only.is_empty()||only==name;
    if enabled("usage") {
        let a=libc::timeval{tv_sec:2,tv_usec:999};
        let b=libc::timeval{tv_sec:1,tv_usec:2};
        // PINNED_MICROS
        let measured=micros(a)+micros(b);
        assert_eq!(measured,3_001_001);
        // USAGE
    }
    if enabled("home") || only=="home_control" {
        let cargo=dir.join("external");
        std::fs::create_dir(&cargo).unwrap();
        std::fs::write(cargo.join("config.toml"),"a=1").unwrap();
        if std::env::var_os("LO_HOME_CHILD").is_some() {
            assert_eq!(cargo_configuration(dir).unwrap(),configuration_digest(dir,Some(&cargo)).unwrap());
        } else {
            let child=Command::new(std::env::current_exe().unwrap())
                .args(["process::lo_entry_witness","--exact","--nocapture"])
                .env("LO_HOME_CHILD","1").env("LO_SKIP_ENTRY",if only.is_empty() {"home_control"} else {"home"})
                .env("CARGO_HOME","external").output().unwrap();
            assert!(child.status.success(),"{}",String::from_utf8_lossy(&child.stderr));
        }
    }
    // ABI probes
    if enabled("scrubbed") {assert!(scrubbed("RUSTFLAGS"));}
    if enabled("reason") {assert!(stopped("interrupted"));}
    if enabled("tail") {assert_eq!(tail("é中",1),"中");}
    if enabled("identity") {
        assert_eq!(leader_matches(std::process::id() as i32,"",""),Some(true));
    }
    if enabled("shell") {
        let cmd=shell_command(dir,"echo ok");
        assert_eq!(cmd.get_program(),"sh");
        assert_eq!(cmd.get_args().count(),2);
        let mut rejected=shell_command(dir,"true\0");
        assert_eq!(rejected.get_args().last().unwrap(),"<string-with-nul>");
        assert_eq!(rejected.spawn().unwrap_err().kind(),std::io::ErrorKind::InvalidInput);
    }
    if enabled("io_error") {
        assert_eq!(process_error(std::io::Error::other("denied"),||"open".into()),"open: denied");
    }
    if enabled("fixture") {
        assert!(crate::test_environment::prepare(&mut Command::new("true"))>=11);
    }
    if enabled("fixture_text") {
        assert_eq!(crate::test_environment::cargo_home(dir),dir.join("target/fixture-cargo-home"));
    }
    if enabled("failure_text") {
        let expired=crate::lease::Lease::acquire(&dir.join("short"),Duration::ZERO).unwrap();
        assert_eq!(expired.check().unwrap_err(),"lease expired; retry the operation with a fresh lease");
        assert_eq!(crate::lease::Lease::acquire(Path::new(""),Duration::ZERO).err().unwrap(),
                   "lock needs a parent directory");
    }
    if enabled("step_lease") || enabled("holder_error") || enabled("lease_failure") {
        // Rust derives the directory entry ".." for "..b". Publication
        // must fail in this private subdirectory and leave no live holder.
        let parent=dir.join("double-dot");
        let invalid=crate::lease::Lease::acquire(&parent.join("..b"),Duration::ZERO);
        assert!(invalid.is_err());
        assert!(!parent.join("..holder.json").exists());
        let dot=dir.join(".lock");
        let max=crate::lease::Lease::acquire(&dot,Duration::from_secs(u64::MAX)).unwrap();
        let holder=dir.join(".lock.holder.json");
        let stored=std::fs::read_to_string(&holder).unwrap();
        assert!(stored.ends_with(&format!(":{}}}",u64::MAX)));
        max.check().unwrap();
        drop(max);
        assert!(!holder.exists());
        let path=dir.join("a.lock");
        let _lease=crate::lease::Lease::acquire(&path,Duration::from_secs(30)).unwrap();
        assert!(path.with_extension("holder.json").is_file());
        std::fs::write(path.with_extension("holder.json"),"{}").unwrap();
        let e=crate::lease::Lease::acquire(&path,Duration::ZERO).err().unwrap();
        assert!(e.contains("missing field `pid` at line 1 column 2"),"{e}");
    }
    if enabled("step_watch") {
        let watch=Watch::start_with(Some(dir),true).unwrap();
        assert!(watch.is_some());
        drop(watch);
    }
    if enabled("log_prefix") {
        let script=r"printf '%08191d' 0; printf '\342\202\254\377'";
        let want=format!("{}€�","0".repeat(8191));
        assert_eq!(capture_lossy(dir,&["sh","-c",script],&[],None).unwrap(),want);
    }
    if enabled("step_run") || enabled("lossy") || enabled("capture_text") {
        assert_eq!(capture_lossy(dir,&["sh","-c","printf '\\377'"],&[],None).unwrap(),"�");
    }
    if enabled("step_run") || enabled("output_row") {
        // The Output row of a failed command: K writes it, Rust only converts.
        let failed=shell(dir,"printf x; exit 3",Instant::now()+Duration::from_secs(60)).unwrap();
        assert_eq!((failed.success,failed.timed_out,failed.code,failed.log.as_str()),(false,false,Some(3),"x"));
        let passed=shell(dir,"exit 0",Instant::now()+Duration::from_secs(60)).unwrap();
        assert_eq!((passed.success,passed.timed_out,passed.code),(true,false,Some(0)));
    }
    if enabled("command_output") || enabled("output_row") {
        let stopped=command_output(Err("budget-exceeded: no time".into())).unwrap();
        assert_eq!((stopped.success,stopped.timed_out,stopped.code,stopped.log.as_str(),stopped.elapsed_ms,stopped.cpu_ms),
                   (false,true,None,"budget-exceeded: no time",0,0));
        assert_eq!(command_output(Err("interrupted".into())).err().as_deref(),Some("interrupted"));
    }
    if enabled("step_reap") {
        let groups=tempfile::tempdir().unwrap();
        let mut child=Command::new("sleep").arg("300").process_group(0).spawn().unwrap();
        let record=groups.path().join(child.id().to_string());
        std::fs::write(&record,format!("stale-token\tstale-time\n{}","x".repeat(70000))).unwrap();
        let result=reap_child_groups_for(groups.path(),Duration::ZERO);
        let _=child.kill();
        let _=child.wait();
        result.unwrap();
        assert!(!record.exists());
    }
    if enabled("config_error") {
        let cargo=dir.join(".cargo");
        std::fs::create_dir_all(&cargo).unwrap();
        let path=cargo.join("config.toml");
        for (doc,reason) in [(b"a=".as_slice(),"TOML parse error at line 1, column 3\n  |\n1 | a=\n  |   ^\nstring values must be quoted, expected literal string\n"),
                             (b"\xff","invalid utf-8 sequence of 1 bytes from index 0"),
                             (b"include=7","include names a path, a list of paths or tables with a path")] {
            std::fs::write(&path,doc).unwrap();
            assert_eq!(configuration_digest(dir,None).unwrap_err(),
                format!("{}: {reason}; Cargo reads this configuration, so it must be a readable file",path.display()));
        }
    }
    if enabled("step_config") || enabled("includes") || enabled("base_sha256") {
        let cargo=dir.join(".cargo");
        std::fs::create_dir_all(&cargo).unwrap();
        std::fs::write(cargo.join("config.toml"),"include='child'").unwrap();
        std::fs::write(cargo.join("child"),"a=1").unwrap();
        let a=configuration_digest(dir,None).unwrap();
        assert_eq!(a.len(),64);
        std::fs::write(cargo.join("child"),"a=2").unwrap();
        assert_ne!(a,configuration_digest(dir,None).unwrap());
    }
    if enabled("subscription") {
        let guard=Interrupts::new().unwrap();
        guard.check().unwrap();
        // REGISTERED
        guard.0.store(true,std::sync::atomic::Ordering::Relaxed);
        assert_eq!(guard.check().unwrap_err(),"interrupted: retry the command");
    }
    if enabled("channel") || enabled("resolve") || enabled("tool") || enabled("environment") || enabled("pin_file") {
        let tool=dir.join("rust-toolchain.toml");
        std::fs::write(dir.join("rust-toolchain"),env!("RUSTUP_TOOLCHAIN")).unwrap();
        assert!(BlockingEnvironment::resolve(dir,None).is_ok());
        std::fs::write(&tool,"toolchain.channel=7").unwrap();
        let e=BlockingEnvironment::resolve(dir,None).err().unwrap();
        assert_eq!(e,"rust-toolchain.toml: declare toolchain.channel");
        std::fs::write(&tool,format!("toolchain.channel='{}'",env!("RUSTUP_TOOLCHAIN"))).unwrap();
        let env=BlockingEnvironment::resolve(dir,None).unwrap();
        let mut cmd=Command::new("true");
        env.apply(&mut cmd);
        let settings=cmd.get_envs().collect::<std::collections::BTreeMap<_,_>>();
        let value=|name:&str|settings[std::ffi::OsStr::new(name)];
        assert!(!value("RUSTUP_TOOLCHAIN").unwrap().is_empty());
        assert!(value("PATH").unwrap().len()>1);
        assert_eq!(value("NO_COLOR").unwrap(),"1");
        assert_eq!(value("FORCE_COLOR"),None);
    }
}
