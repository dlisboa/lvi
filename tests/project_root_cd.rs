//! `:cd` sets the project root. This test changes the working directory
//! of the process, so it has a test binary of its own.

use std::fs;

use lvi::testing::harness::Harness;

#[test]
fn cd_sets_the_root_and_the_working_directory() {
    let before = std::env::current_dir().expect("a working directory");
    let dir = std::env::temp_dir().join(format!("lvi-project-root-cd-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("sub")).expect("create dir");
    fs::write(dir.join("sub/only_here.txt"), "x\n").expect("write file");

    let mut h = Harness::with_size("", 100, 24);
    h.keys(&format!(":cd {}<CR>", dir.display()));
    h.keys(":cd sub<CR>");
    let cwd = std::env::current_dir().expect("a working directory");
    std::env::set_current_dir(&before).expect("restore the working directory");

    assert!(cwd.ends_with("sub"), "{}", cwd.display());
    assert_eq!(h.app.editor.root, cwd);
    h.keys("<Space>f");
    assert!(h.screen().contains("only_here.txt"), "{}", h.screen());
}
