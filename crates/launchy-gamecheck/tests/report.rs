use launchy_gamecheck::report::{JsonLinesWriter, ReportEvent};

#[test]
fn json_lines_writer_emits_one_object_per_line() {
    let mut output = Vec::new();
    {
        let mut writer = JsonLinesWriter::new(&mut output);
        writer
            .write(&ReportEvent::new("alpha", 42, "started", "ready"))
            .unwrap();
        writer
            .write(&ReportEvent::new("alpha", 42, "exited", "done"))
            .unwrap();
    }
    let source = String::from_utf8(output).unwrap();
    assert_eq!(source.lines().count(), 2);
    assert!(source.contains("\"kind\":\"started\""));
}
