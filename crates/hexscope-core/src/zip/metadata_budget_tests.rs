use super::testing::{Archive, Entry, build};
use super::{inspect_zip_budgeted, parse_zip, parse_zip_budgeted};
use crate::coverage::{CoverageScorecard, CoverageStatus};
use crate::docs::Concern;
use crate::document::Document;
use crate::resource::{BudgetError, ResourceAmounts, ResourceBudget, ResourceKind, ResourceLimits};
use crate::summary::summary_of;

fn budget(expanded: u64, max_depth: u32) -> ResourceBudget {
    ResourceBudget::new(ResourceLimits {
        totals: ResourceAmounts {
            read_bytes: u64::MAX,
            allocation_bytes: u64::MAX,
            expanded_bytes: expanded,
            ..Default::default()
        },
        max_depth,
    })
}

fn office() -> Vec<u8> {
    build(&Archive {
        entries: vec![
            Entry::new("docProps/core.xml", b"<dc:creator>Olena</dc:creator>", 0),
            Entry::new("docProps/app.xml", b"<Company>Studio</Company>", 8),
        ],
        ..Default::default()
    })
    .bytes
}

#[test]
fn office_properties_use_one_budget_and_preserve_legacy_facts() {
    let bytes = office();
    let legacy = parse_zip(&bytes);
    let total: u64 = legacy.entries.iter().map(|e| e.uncompressed).sum();
    let mut b = budget(total, 0);
    let inspected = parse_zip_budgeted(&bytes, &mut b).unwrap();
    assert_eq!(inspected.entries, legacy.entries);
    let facts = |d: &super::ZipDocument| {
        d.facts
            .iter()
            .map(|f| (f.kind, f.text.clone(), f.node))
            .collect::<Vec<_>>()
    };
    assert_eq!(facts(&inspected), facts(&legacy));
    assert_eq!(b.used().expanded_bytes, total);
    assert_eq!(b.used().allocation_bytes, total);

    let mut b = budget(total - 1, 0);
    assert!(matches!(
        parse_zip_budgeted(&bytes, &mut b),
        Err(BudgetError::Exhausted {
            kind: ResourceKind::ExpandedBytes,
            ..
        })
    ));
    assert_eq!(b.used().expanded_bytes, legacy.entries[0].uncompressed);
}

#[test]
fn nested_workbook_shares_outer_reservation_and_checks_depth() {
    let nested = build(&Archive {
        entries: vec![Entry::new(
            "xl/workbook.xml",
            b"<sheet name=\"Private\"/>",
            8,
        )],
        ..Default::default()
    })
    .bytes;
    let outer = build(&Archive {
        entries: vec![Entry::new("word/embeddings/book.xlsx", &nested, 8)],
        ..Default::default()
    })
    .bytes;
    let outer_size = nested.len() as u64;
    let inner_size = parse_zip(&nested).entries[0].uncompressed;
    let mut b = budget(outer_size + inner_size, 1);
    let inspected = parse_zip_budgeted(&outer, &mut b).unwrap();
    assert!(inspected.facts.iter().any(|f| f.text.contains("Private")));
    assert_eq!(b.used().expanded_bytes, outer_size + inner_size);
    assert_eq!(b.peak_depth(), 1);

    let mut b = budget(outer_size, 1);
    assert!(matches!(
        parse_zip_budgeted(&outer, &mut b),
        Err(BudgetError::Exhausted {
            kind: ResourceKind::ExpandedBytes,
            ..
        })
    ));
    assert_eq!(b.used().expanded_bytes, outer_size);

    let mut b = budget(u64::MAX, 0);
    assert!(matches!(
        parse_zip_budgeted(&outer, &mut b),
        Err(BudgetError::DepthExceeded {
            requested: 1,
            limit: 0
        })
    ));
}

#[test]
fn odf_detection_and_metadata_share_the_budget() {
    let bytes = build(&Archive {
        entries: vec![
            Entry::new("mimetype", b"application/vnd.oasis.opendocument.text", 0),
            Entry::new("meta.xml", b"<dc:title>Private title</dc:title>", 8),
        ],
        ..Default::default()
    })
    .bytes;
    let legacy = parse_zip(&bytes);
    let total: u64 = legacy.entries.iter().map(|e| e.uncompressed).sum();
    let mut b = budget(total, 0);
    let inspected = parse_zip_budgeted(&bytes, &mut b).unwrap();
    assert!(inspected.odf);
    assert!(inspected.facts.iter().any(|f| f.text == "Private title"));
    assert_eq!(b.used().expanded_bytes, total);
    let mut b = budget(total - 1, 0);
    assert!(matches!(
        parse_zip_budgeted(&bytes, &mut b),
        Err(BudgetError::Exhausted { .. })
    ));
}

#[test]
fn cancelled_analysis_admits_no_metadata_work() {
    let mut b = budget(u64::MAX, 1);
    b.cancel();
    assert!(matches!(
        parse_zip_budgeted(&office(), &mut b),
        Err(BudgetError::Cancelled)
    ));
    assert_eq!(b.used(), ResourceAmounts::default());
}

#[test]
fn partial_inspection_keeps_prior_facts_without_damage_or_false_complete() {
    let bytes = office();
    let legacy = parse_zip(&bytes);
    let first_size = legacy.entries[0].uncompressed;
    let mut b = budget(first_size, 0);
    let inspected = inspect_zip_budgeted(&bytes, &mut b).unwrap();
    assert_eq!(inspected.entries(), legacy.entries.as_slice());
    assert!(matches!(
        inspected.limitation(),
        Some(BudgetError::Exhausted {
            kind: ResourceKind::ExpandedBytes,
            ..
        })
    ));
    assert!(inspected.facts().iter().any(|f| f.kind == "author"));
    assert!(!inspected.facts().iter().any(|f| f.kind == "company"));
    let summary = inspected.summary();
    assert_eq!(summary.inspection_status(), CoverageStatus::Partial);
    assert_eq!(summary.count(Concern::Damage), 0);
    let mut scorecard = CoverageScorecard::default();
    scorecard.record(&summary, bytes.len() as u64, std::time::Duration::ZERO);
    let row = scorecard.formats().next().unwrap();
    assert_eq!((row.complete, row.partial, row.unsupported), (0, 1, 0));
    assert!(inspected.into_result().is_err());
}

#[test]
fn unrestricted_budget_summary_matches_legacy() {
    let bytes = office();
    let mut b = budget(u64::MAX, 1);
    let inspected = inspect_zip_budgeted(&bytes, &mut b).unwrap();
    assert_eq!(inspected.limitation(), None);
    assert_eq!(
        inspected.summary(),
        summary_of(&Document::Zip(parse_zip(&bytes)))
    );
    assert!(inspected.into_result().is_ok());
}

#[test]
fn interrupted_sheet_aggregation_does_not_publish_prefix_as_total() {
    let bytes = build(&Archive {
        entries: vec![
            Entry::new("docProps/core.xml", b"<dc:creator>Olena</dc:creator>", 0),
            Entry::new("xl/worksheets/sheet1.xml", b"<row hidden=\"1\"/>", 0),
            Entry::new("xl/worksheets/sheet2.xml", b"<row hidden=\"1\"/>", 0),
        ],
        ..Default::default()
    })
    .bytes;
    let legacy = parse_zip(&bytes);
    assert!(legacy.facts.iter().any(|f| f.kind == "hiddencells"));
    let first_two: u64 = legacy.entries[..2].iter().map(|e| e.uncompressed).sum();
    let mut b = budget(first_two, 0);
    let inspected = inspect_zip_budgeted(&bytes, &mut b).unwrap();
    assert_eq!(
        inspected.summary().inspection_status(),
        CoverageStatus::Partial
    );
    assert!(inspected.facts().iter().any(|f| f.kind == "author"));
    assert!(!inspected.facts().iter().any(|f| f.kind == "hiddencells"));
    assert_eq!(b.used().expanded_bytes, first_two);
}

#[test]
fn cancelled_partial_api_stops_before_root_parsing() {
    let mut b = budget(u64::MAX, 1);
    b.cancel();
    assert!(matches!(
        inspect_zip_budgeted(&office(), &mut b),
        Err(BudgetError::Cancelled)
    ));
    assert_eq!(b.used(), ResourceAmounts::default());
}
