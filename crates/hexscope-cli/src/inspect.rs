//! Aggregate resource limits for one command-line inspection.

use hexscope_core::{
    document::{BudgetedDocument, parse_budgeted},
    resource::{ResourceAmounts, ResourceBudget, ResourceLimits},
    summary::Summary,
};

/// Whole-file reads stop at 512 MiB, so 1 GiB of reads covers repeated and
/// nested reads. 2 GiB of expanded metadata bounds pathological combinations
/// while leaving the measured large workbook (85 MB from a 228 KB archive)
/// complete with wide headroom. Depth one is the existing embedded traversal.
const METADATA_LIMITS: ResourceLimits = ResourceLimits {
    totals: ResourceAmounts {
        read_bytes: 1024 * 1024 * 1024,
        allocation_bytes: 2 * 1024 * 1024 * 1024,
        nodes: u64::MAX,
        expanded_bytes: 2 * 1024 * 1024 * 1024,
        work_units: u64::MAX,
    },
    max_depth: 1,
};

pub(super) fn document(bytes: &[u8]) -> BudgetedDocument {
    document_with(bytes, METADATA_LIMITS)
}

fn document_with(bytes: &[u8], limits: ResourceLimits) -> BudgetedDocument {
    let mut budget = ResourceBudget::new(limits);
    parse_budgeted(bytes, &mut budget)
        .expect("the fixed metadata limits always admit the root checkpoint")
}

pub(super) fn summary(bytes: &[u8]) -> Summary {
    document(bytes).summary()
}

#[cfg(test)]
mod tests {
    use super::*;
    use hexscope_core::coverage::CoverageStatus;

    fn office_fixture() -> Vec<u8> {
        std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../hexscope-core/tests/fixtures/all-office-properties.docx"
        ))
        .expect("office fixture")
    }

    #[test]
    fn a_spent_budget_makes_a_summary_partial() {
        let bytes = office_fixture();
        let limits = ResourceLimits {
            totals: ResourceAmounts::default(),
            max_depth: 1,
        };
        let inspected = document_with(&bytes, limits);
        assert!(inspected.limitation().is_some());
        let summary = inspected.summary();
        assert_eq!(summary.inspection_status(), CoverageStatus::Partial);
        assert!(!summary.complete);
    }

    #[test]
    fn the_cli_limits_leave_the_fixture_complete() {
        let bytes = office_fixture();
        let inspected = document(&bytes);
        assert_eq!(inspected.limitation(), None);
        assert!(inspected.summary().complete);
    }
}
