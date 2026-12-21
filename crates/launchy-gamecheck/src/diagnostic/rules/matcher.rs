use super::super::Severity;

pub struct Rule {
    pub needles: &'static [&'static str],
    pub severity: Severity,
}

impl Rule {
    pub fn matches(&self, message: &str) -> bool {
        self.needles.iter().any(|needle| message.contains(needle))
    }
}
