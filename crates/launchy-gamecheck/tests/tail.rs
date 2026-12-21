use launchy_gamecheck::monitor::EventTail;
use std::io::Write;

#[test]
fn tail_reads_complete_lines_and_keeps_partial_lines() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("events.jsonl");
    let mut file = std::fs::File::create(&path).unwrap();
    writeln!(file, "first").unwrap();
    write!(file, "second").unwrap();
    file.flush().unwrap();
    let mut tail = EventTail::new(&path);
    assert_eq!(tail.read_new().unwrap(), vec!["first"]);
    writeln!(file, " line").unwrap();
    assert_eq!(tail.read_new().unwrap(), vec!["second line"]);
}

#[test]
fn missing_file_is_ignored() {
    let directory = tempfile::tempdir().unwrap();
    let mut tail = EventTail::new(directory.path().join("missing"));
    assert!(tail.read_new().unwrap().is_empty());
}
