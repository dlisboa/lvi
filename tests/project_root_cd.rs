//! `:cd` changes the working directory only. This test changes the
//! working directory of the process, so it has a test binary of its own.

use std::fs;

use vibi::testing::harness::Harness;

#[test]
fn cd_changes_the_working_directory_but_not_a_document_root() {
    let before = std::env::current_dir().expect("a working directory");
    let base = fs::canonicalize(std::env::temp_dir()).expect("the temp directory");
    let dir = base.join(format!("vibi-project-root-cd-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("proj/.git")).expect("create .git");
    fs::write(dir.join("proj/in_proj.txt"), "x\n").expect("write file");
    fs::create_dir_all(dir.join("sub")).expect("create dir");
    fs::write(dir.join("sub/only_here.txt"), "x\n").expect("write file");

    let mut h = Harness::with_size("", 100, 24);
    h.keys(&format!(
        ":e {}<CR>",
        dir.join("proj/in_proj.txt").display()
    ));
    h.keys(&format!(":cd {}<CR>", dir.display()));
    h.keys(":cd sub<CR>");
    let cwd = std::env::current_dir().expect("a working directory");
    let doc_root = h.app.editor.project_root();
    h.keys(":enew<CR>");
    let unnamed_root = h.app.editor.project_root();
    h.keys("<Space>f");
    let screen = h.screen();
    std::env::set_current_dir(&before).expect("restore the working directory");

    assert_eq!(cwd, dir.join("sub"));
    assert_eq!(doc_root, dir.join("proj"));
    assert_eq!(unnamed_root, cwd);
    assert!(screen.contains("only_here.txt"), "{screen}");
}
