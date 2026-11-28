//! Static rule registry: every rule, in the fixed order they run (sorted by id).

use crate::rule::Rule;
use crate::rules::ix_sw_001::UncheckedSendable;

static RULES: &[&dyn Rule] = &[&UncheckedSendable];

/// All rules, sorted by id. The order is fixed so output is deterministic.
pub fn rules() -> &'static [&'static dyn Rule] {
    RULES
}

/// The rule with `id`, if registered.
pub fn rule(id: &str) -> Option<&'static dyn Rule> {
    RULES.iter().copied().find(|rule| rule.meta().id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_and_sorted() {
        let ids: Vec<&str> = rules().iter().map(|r| r.meta().id).collect();
        let mut sorted = ids.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(ids, sorted);
    }

    #[test]
    fn engine_reserved_id_is_not_a_rule() {
        assert!(rule(crate::scan::PARTIAL_ANALYSIS_ID).is_none());
    }
}
