//! Findings: one result from any producer (a syntax rule, the compiler, the agent).

/// One result from any producer.
///
/// Placeholder for milestone M0.1. The fields (`schema_version`, `rule_id`, `class`,
/// `severity`, `confidence`, `range`, `message`, `evidence`, ...) arrive in M1.1, as
/// specified in "Core data model" in `docs/DESIGN.md`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Finding {}

#[cfg(test)]
mod tests {
    use super::Finding;

    #[test]
    fn default_finding_equals_its_clone() {
        let finding = Finding::default();
        assert_eq!(finding.clone(), finding);
    }
}
