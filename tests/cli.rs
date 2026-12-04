use std::env::temp_dir;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio, id};
use std::sync::atomic::{AtomicU32, Ordering};

struct TempDir(PathBuf);
impl TempDir {
    pub fn new(testcase_name: &str) -> io::Result<Self> {
        let mut dir = temp_dir();
        let mut folder_name = "temp_dir_".to_string();
        folder_name += &id().to_string();
        folder_name.push('_');
        let counter = COUNTER.fetch_add(1, Ordering::Relaxed);
        folder_name += &counter.to_string();
        folder_name.push('_');
        folder_name += testcase_name;
        dir.push(folder_name);
        fs::create_dir(&dir)?;
        Ok(Self(dir))
    }

    pub fn as_path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        _ = fs::remove_dir_all(&self.0);
    }
}

static COUNTER: AtomicU32 = AtomicU32::new(0);

#[test]
fn read_from_stdin() {
    let exec_file = env!("CARGO_BIN_EXE_mycat");
    let mut command = Command::new(exec_file);
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Child should spawn successfully");

    let mut input = child.stdin.take().unwrap();
    input
        .write_all(b"Hello World!")
        .expect("We should be able to write in stdin");
    drop(input);

    let output = child
        .wait_with_output()
        .expect("Program should run successfully");

    assert!(output.status.success());
    assert_eq!(output.stdout.as_slice(), b"Hello World!");
    assert!(output.stderr.is_empty());
}

#[test]
fn read_from_one_file() {
    let file_content = b"Hello from file!";
    let dir = TempDir::new("read_from_one_file").expect("Folder should be created");
    let path = dir.as_path().join("file.txt");
    let mut file = File::create(&path).unwrap();
    file.write_all(file_content).unwrap();
    drop(file);

    let exec_file = env!("CARGO_BIN_EXE_mycat");
    let mut command = Command::new(exec_file);
    command.arg(&path);
    let child = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Child should spawn successfully");

    let output = child
        .wait_with_output()
        .expect("Program should run successfully");

    assert!(output.status.success());
    assert_eq!(output.stdout.as_slice(), file_content);
    assert!(output.stderr.is_empty());
}

#[test]
fn read_from_multiple_files() {
    let dir = TempDir::new("read_from_multiple_files").expect("Folder should be created");

    let file1_content = b"Hello ";
    let path1 = dir.as_path().join("file1.txt");
    let mut file1 = File::create(&path1).unwrap();
    file1.write_all(file1_content).unwrap();
    drop(file1);

    let file2_content = b"World!";
    let path2 = dir.as_path().join("file2.txt");
    let mut file2 = File::create(&path2).unwrap();
    file2.write_all(file2_content).unwrap();
    drop(file2);

    let exec_file = env!("CARGO_BIN_EXE_mycat");
    let mut command = Command::new(exec_file);
    command.args([&path1, &path2]);
    let child = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Child should spawn successfully");

    let output = child
        .wait_with_output()
        .expect("Program should run successfully");

    assert!(output.status.success());
    assert_eq!(
        output.stdout.as_slice(),
        [file1_content.as_slice(), file2_content.as_slice()].concat()
    );
    assert!(output.stderr.is_empty());
}

#[test]
fn returns_failure_when_any_file_is_missing() {
    let dir =
        TempDir::new("returns_failure_when_any_file_is_missing").expect("Folder should be created");

    let file1_content = b"Hello ";
    let path1 = dir.as_path().join("file1.txt");
    let mut file1 = File::create(&path1).unwrap();
    file1.write_all(file1_content).unwrap();
    drop(file1);

    let file2_content = b"World!";
    let path2 = dir.as_path().join("file2.txt");
    let mut file2 = File::create(&path2).unwrap();
    file2.write_all(file2_content).unwrap();
    drop(file2);

    let missing_file_path = dir.as_path().join("missing.txt");

    let exec_file = env!("CARGO_BIN_EXE_mycat");
    let mut command = Command::new(exec_file);
    command.args([&path1, &missing_file_path, &path2]);
    let child = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Child should spawn successfully");

    let output = child
        .wait_with_output()
        .expect("Program should run successfully");

    assert!(!output.status.success());
    assert_eq!(
        output.stdout.as_slice(),
        [file1_content.as_slice(), file2_content.as_slice()].concat()
    );
    assert!(!output.stderr.is_empty());
}

#[test]
fn fails_when_write_fails() {
    let exec_file = env!("CARGO_BIN_EXE_mycat");
    let mut command = Command::new(exec_file);
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(File::create("/dev/full").unwrap())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Child should spawn successfully");

    let mut input = child.stdin.take().unwrap();
    input
        .write_all(b"Hello World!")
        .expect("We should be able to write in stdin");
    drop(input);

    let output = child
        .wait_with_output()
        .expect("Program should run successfully");

    assert!(!output.status.success());

    let error_message = b"Error writing into Stdout";
    assert!(
        output
            .stderr
            .windows(error_message.len())
            .any(|window| { window == error_message })
    );
}
