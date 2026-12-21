use launchy_gamecheck::{DiagnosticRules, Severity};

#[test]
fn known_errors_are_classified() {
    let rules = DiagnosticRules;
    assert_eq!(
        rules.classify("shader compilation failed", None),
        Severity::Minor
    );
    assert_eq!(
        rules.classify("texture missing after update", None),
        Severity::Minor
    );
    assert_eq!(rules.classify("out of memory", None), Severity::Moderate);
    assert_eq!(
        rules.classify("kernel panic: filesystem corruption", None),
        Severity::Critical
    );
}

#[test]
fn unknown_errors_are_moderate() {
    assert_eq!(
        DiagnosticRules.classify("unexpected failure", None),
        Severity::Moderate
    );
}

#[test]
fn explicit_severity_is_preserved() {
    assert_eq!(
        DiagnosticRules.classify("error", Some(Severity::Critical)),
        Severity::Critical
    );
}
