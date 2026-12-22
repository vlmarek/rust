use std::env::*;
use std::path::Path;

mod common;

#[test]
#[cfg_attr(
    any(target_os = "emscripten", target_os = "wasi", target_env = "sgx", target_os = "l4re"),
    ignore
)]
fn test_self_exe_path() {
    let path = current_exe();
    assert!(path.is_ok());
    let path = path.unwrap();

    // Hard to test this function
    assert!(path.is_absolute());
}

#[test]
#[cfg(any(target_os = "solaris", target_os = "illumos"))]
fn current_exe_hard_link() {
    use std::fs;
    use std::path::PathBuf;
    use std::process::Command;

    const CHILD_PATH: &str = "RUST_STD_TEST_CURRENT_EXE_HARD_LINK";
    if let Some(expected) = var_os(CHILD_PATH) {
        assert_eq!(current_exe().unwrap(), PathBuf::from(expected));
        return;
    }

    for alias in ["alias", "deps/alias"] {
        let temp = common::tmpdir();
        let directory = fs::canonicalize(temp.path()).unwrap();
        let child = directory.join("program");
        fs::copy(current_exe().unwrap(), &child).unwrap();

        let alias = directory.join(alias);
        fs::create_dir_all(alias.parent().unwrap()).unwrap();
        fs::hard_link(&child, &alias).unwrap();

        let output = Command::new(&child)
            .args(["--exact", "current_exe_hard_link", "--nocapture"])
            .env(CHILD_PATH, &child)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
    }
}

#[test]
#[cfg(any(target_os = "solaris", target_os = "illumos"))]
fn current_exe_fallback() {
    use std::fs;
    use std::path::PathBuf;
    use std::process::Command;

    const CHILD_PATH: &str = "RUST_STD_TEST_CURRENT_EXE_FALLBACK";
    const MODE: &str = "RUST_STD_TEST_CURRENT_EXE_MODE";
    if let Some(expected) = var_os(CHILD_PATH) {
        let mut expected = PathBuf::from(expected);
        match var(MODE).unwrap().as_str() {
            "relative" => {}
            "chdir" => set_current_dir(expected.parent().unwrap().join("other")).unwrap(),
            "rename" | "replace" => {
                let renamed = expected.with_file_name("renamed");
                fs::rename(&expected, &renamed).unwrap();
                if var(MODE).unwrap() == "replace" {
                    fs::write(&expected, b"other").unwrap();
                }
                expected = renamed;
            }
            _ => unreachable!(),
        }
        assert_eq!(current_exe().unwrap(), expected);
        return;
    }

    for mode in ["relative", "chdir", "rename", "replace"] {
        let temp = common::tmpdir();
        let directory = fs::canonicalize(temp.path()).unwrap();
        let child = directory.join("program");
        fs::copy(current_exe().unwrap(), &child).unwrap();
        fs::create_dir(directory.join("other")).unwrap();
        fs::write(directory.join("other/program"), b"other").unwrap();

        let output = Command::new("./program")
            .current_dir(&directory)
            .args(["--exact", "current_exe_fallback", "--nocapture"])
            .env(CHILD_PATH, &child)
            .env(MODE, mode)
            .output()
            .unwrap();
        assert!(output.status.success(), "{mode}: {output:?}");
    }
}

#[test]
fn test() {
    assert!(!Path::new("test-path").is_absolute());

    #[cfg(not(target_env = "sgx"))]
    current_dir().unwrap();
}

#[test]
#[cfg(windows)]
fn split_paths_windows() {
    use std::path::PathBuf;

    fn check_parse(unparsed: &str, parsed: &[&str]) -> bool {
        split_paths(unparsed).collect::<Vec<_>>()
            == parsed.iter().map(|s| PathBuf::from(*s)).collect::<Vec<_>>()
    }

    assert!(check_parse("", &mut [""]));
    assert!(check_parse(r#""""#, &mut [""]));
    assert!(check_parse(";;", &mut ["", "", ""]));
    assert!(check_parse(r"c:\", &mut [r"c:\"]));
    assert!(check_parse(r"c:\;", &mut [r"c:\", ""]));
    assert!(check_parse(r"c:\;c:\Program Files\", &mut [r"c:\", r"c:\Program Files\"]));
    assert!(check_parse(r#"c:\;c:\"foo"\"#, &mut [r"c:\", r"c:\foo\"]));
    assert!(check_parse(r#"c:\;c:\"foo;bar"\;c:\baz"#, &mut [r"c:\", r"c:\foo;bar\", r"c:\baz"]));
}

#[test]
#[cfg(unix)]
fn split_paths_unix() {
    use std::path::PathBuf;

    fn check_parse(unparsed: &str, parsed: &[&str]) -> bool {
        split_paths(unparsed).collect::<Vec<_>>()
            == parsed.iter().map(|s| PathBuf::from(*s)).collect::<Vec<_>>()
    }

    assert!(check_parse("", &mut [""]));
    assert!(check_parse("::", &mut ["", "", ""]));
    assert!(check_parse("/", &mut ["/"]));
    assert!(check_parse("/:", &mut ["/", ""]));
    assert!(check_parse("/:/usr/local", &mut ["/", "/usr/local"]));
}

#[test]
#[cfg(target_os = "uefi")]
fn split_paths_uefi() {
    use std::path::PathBuf;

    fn check_parse(unparsed: &str, parsed: &[&str]) -> bool {
        split_paths(unparsed).collect::<Vec<_>>()
            == parsed.iter().map(|s| PathBuf::from(*s)).collect::<Vec<_>>()
    }

    assert!(check_parse("", &mut [""]));
    assert!(check_parse(";;", &mut ["", "", ""]));
    assert!(check_parse(r"fs0:\", &mut [r"fs0:\"]));
    assert!(check_parse(r"fs0:\;", &mut [r"fs0:\", ""]));
    assert!(check_parse(r"fs0:\;fs0:\boot\", &mut [r"fs0:\", r"fs0:\boot\"]));
}

#[test]
#[cfg(unix)]
fn join_paths_unix() {
    use std::ffi::OsStr;

    fn test_eq(input: &[&str], output: &str) -> bool {
        &*join_paths(input.iter().cloned()).unwrap() == OsStr::new(output)
    }

    assert!(test_eq(&[], ""));
    assert!(test_eq(&["/bin", "/usr/bin", "/usr/local/bin"], "/bin:/usr/bin:/usr/local/bin"));
    assert!(test_eq(&["", "/bin", "", "", "/usr/bin", ""], ":/bin:::/usr/bin:"));
    assert!(join_paths(["/te:st"].iter().cloned()).is_err());
}

#[test]
#[cfg(windows)]
fn join_paths_windows() {
    use std::ffi::OsStr;

    fn test_eq(input: &[&str], output: &str) -> bool {
        &*join_paths(input.iter().cloned()).unwrap() == OsStr::new(output)
    }

    assert!(test_eq(&[], ""));
    assert!(test_eq(&[r"c:\windows", r"c:\"], r"c:\windows;c:\"));
    assert!(test_eq(&["", r"c:\windows", "", "", r"c:\", ""], r";c:\windows;;;c:\;"));
    assert!(test_eq(&[r"c:\te;st", r"c:\"], r#""c:\te;st";c:\"#));
    assert!(join_paths([r#"c:\te"st"#].iter().cloned()).is_err());
}

#[test]
fn args_debug() {
    assert_eq!(
        format!("Args {{ inner: {:?} }}", args().collect::<Vec<_>>()),
        format!("{:?}", args())
    );
}

#[test]
fn args_os_debug() {
    assert_eq!(
        format!("ArgsOs {{ inner: {:?} }}", args_os().collect::<Vec<_>>()),
        format!("{:?}", args_os())
    );
}

#[test]
fn vars_debug() {
    assert_eq!(
        format!("Vars {{ inner: {:?} }}", vars().collect::<Vec<_>>()),
        format!("{:?}", vars())
    );
}

#[test]
fn vars_os_debug() {
    assert_eq!(
        format!("VarsOs {{ inner: {:?} }}", vars_os().collect::<Vec<_>>()),
        format!("{:?}", vars_os())
    );
}
