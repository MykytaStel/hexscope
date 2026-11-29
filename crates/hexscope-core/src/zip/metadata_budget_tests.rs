use super::testing::{Archive, Entry, build};
use super::{parse_zip, parse_zip_budgeted};
use crate::resource::{BudgetError, ResourceAmounts, ResourceBudget, ResourceKind, ResourceLimits};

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
