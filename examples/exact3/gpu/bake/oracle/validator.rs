use exact_gpu_bake::SpirvValidator;
use std::{env, fs, io::Read, path::PathBuf};
const VERSIONS: [&str; 6] = [
    "",
    "SPIRV-Tools v2025.1",
    "SPIRV-Tools v2025.1 ",
    "SPIRV-Tools v2025.1 local\n",
    "SPIRV-Tools v2025.10 ",
    " SPIRV-Tools v2025.1 ",
];

pub fn instrument() {
    let path = PathBuf::from(env::args().next().unwrap());
    let Some(rest) = path
        .file_name()
        .unwrap()
        .to_str()
        .unwrap()
        .strip_prefix("validator-")
    else {
        return;
    };
    let n = rest.parse::<usize>().unwrap();
    let args = env::args().skip(1).collect::<Vec<_>>();
    if args == ["--version"] {
        print!("{}", VERSIONS[n % 6]);
        std::process::exit((n / 6) as i32)
    }
    assert_eq!(args, ["--target-env", "vulkan1.1", "-"]);
    let mut buf = vec![];
    std::io::stdin().read_to_end(&mut buf).unwrap();
    fs::write(path.with_extension("bin"), buf).unwrap();
    if n == 2 {
        eprint!("test refusal");
        std::process::exit(1);
    }
    std::process::exit(0)
}

pub fn vectors() {
    for n in 0..12 {
        let path = PathBuf::from(env!("S")).join(format!("validator-{n}"));
        let _ = fs::remove_file(&path);
        std::os::unix::fs::symlink(env::current_exe().unwrap(), &path).unwrap();
        let result = SpirvValidator::open(&path);
        println!(
            "probe {} {} {}",
            n < 6,
            crate::hex(VERSIONS[n % 6].as_bytes()),
            result.is_ok()
        );
        if let Ok(v) = result {
            let words = [0x07230203, 0, 0x80000001, u32::MAX];
            let answer = v.validate_module(&words);
            if n == 2 {
                assert_eq!(
                    answer.unwrap_err(),
                    "spirv-val rejected the shader: test refusal"
                );
            } else {
                answer.unwrap();
            }
            println!(
                "pipe {} {} {}",
                crate::list(&words),
                crate::hex(&fs::read(path.with_extension("bin")).unwrap()),
                n == 2
            );
        }
    }
}
