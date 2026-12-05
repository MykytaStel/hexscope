//! Reports how much of an explicit operation budget each file's metadata
//! reads consume. Run it before choosing or changing a caller's limits:
//!
//!     cargo run -p hexscope-core --example budget_report -- FILE...
//!
//! The counters are cumulative requests, not heap or peak memory. The limits
//! here are effectively unlimited so the report shows the work a complete
//! inspection asked for, and whether any measured stage stopped.

use hexscope_core::document::parse_budgeted;
use hexscope_core::resource::{ResourceAmounts, ResourceBudget, ResourceLimits};

fn main() {
    let paths: Vec<String> = std::env::args().skip(1).collect();
    if paths.is_empty() {
        eprintln!("usage: budget_report FILE...");
        std::process::exit(2);
    }
    println!("file\tinput\tformat\tread\texpanded\tallocation\tlimitation");
    for path in paths {
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) => {
                eprintln!("{path}: {error}");
                continue;
            }
        };
        let unlimited = ResourceAmounts {
            read_bytes: u64::MAX,
            allocation_bytes: u64::MAX,
            nodes: u64::MAX,
            expanded_bytes: u64::MAX,
            work_units: u64::MAX,
        };
        let mut budget = ResourceBudget::new(ResourceLimits {
            totals: unlimited,
            max_depth: 2,
        });
        let inspection = match parse_budgeted(&bytes, &mut budget) {
            Ok(inspection) => inspection,
            Err(error) => {
                eprintln!("{path}: {error:?}");
                continue;
            }
        };
        let used = budget.used();
        println!(
            "{path}\t{}\t{:?}\t{}\t{}\t{}\t{:?}",
            bytes.len(),
            inspection.document().format(),
            used.read_bytes,
            used.expanded_bytes,
            used.allocation_bytes,
            inspection.limitation(),
        );
    }
}
