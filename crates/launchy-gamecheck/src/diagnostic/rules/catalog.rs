use super::super::Severity;
use super::matcher::Rule;

#[derive(Clone, Copy, Debug, Default)]
pub struct DiagnosticRules;

impl DiagnosticRules {
    pub fn classify(&self, message: &str, explicit: Option<Severity>) -> Severity {
        let message = message.to_lowercase();
        let mut severity = explicit.unwrap_or(Severity::Minor);
        for rule in Self::rules() {
            if rule.matches(&message) {
                severity = severity.max(rule.severity);
            }
        }
        if explicit.is_none() && severity == Severity::Minor && !Self::has_known_rule(&message) {
            return Severity::Moderate;
        }
        severity
    }

    fn has_known_rule(message: &str) -> bool {
        Self::rules().iter().any(|rule| rule.matches(message))
    }

    fn rules() -> &'static [Rule] {
        &[
            Rule {
                needles: &[
                    "shader compilation failed",
                    "texture missing",
                    "audio device unavailable",
                ],
                severity: Severity::Minor,
            },
            Rule {
                needles: &[
                    "kernel panic",
                    "filesystem corruption",
                    "corrupt filesystem",
                    "security violation",
                    "failed to mount",
                    "permission denied",
                    "segmentation fault",
                ],
                severity: Severity::Critical,
            },
            Rule {
                needles: &[
                    "out of memory",
                    "failed to load",
                    "crash",
                    "exception",
                    "error",
                ],
                severity: Severity::Moderate,
            },
        ]
    }
}
