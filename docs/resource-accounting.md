# Shared resource accounting — 0.25-A

This first slice introduces `hexscope_core::resource` without changing existing
parser limits, dispatch, findings, or the CLI/WASM wire format.

## Contract

- One operation owns a mutable `ResourceBudget`; child calls borrow it.
- Cumulative counters track admitted read bytes, requested allocation bytes,
  nodes, expanded output bytes and caller-defined work units.
- Allocation accounting is cumulative requested bytes, **not** actual RSS,
  live heap, allocator overhead or measured peak memory. It is not refunded.
- Charge before the work; a failed charge changes no counters. Successfully
  admitted work remains charged if the subsequent operation fails.
- Repeated reads count again. Work units must be documented by each caller.
- Root depth is zero. Depth is an absolute caller-supplied value, not a
  cumulative count; child depth must be computed with checked arithmetic.
- Cancellation is sticky and cooperative in the current operation. This
  primitive does not signal a browser worker or interrupt a running decoder.
- Budget exhaustion and cancellation are typed limitations, not file damage.
  The existing inspection status is unchanged until integration.

All limits are explicit. No format limit is increased and no default admission
policy is introduced in this slice. The counters use checked admission on
u64 totals so the contract is identical on native and wasm32 targets.

## Next integration

1. Audit existing per-format caps and map their units and ownership.
2. Add budget-aware extraction and nested traversal entry points, retaining
   current APIs and local caps until aggregate behavior is measured.
3. Connect typed limitations to partial inspection status and existing
   cancellation boundaries; verify native/browser parity.
4. Extend accounting to tree growth, long scans and other bounded operations.
   Track live retained memory separately if required; do not mislabel
   cumulative allocation requests as heap measurements.

## Acceptance

```sh
cargo fmt --all -- --check
cargo test -p hexscope-core --all-features resource::tests
cargo test -p hexscope-core --no-default-features resource::tests
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```

Run the existing CI and WASM size/capability gates before merging. This slice
does not claim production enforcement, physical device measurements or a
completed 0.25-A migration.

## 0.25-B — opt-in ZIP extraction

`zip::extract_budgeted` and `zip::extract_compressed_budgeted` share the
caller's budget across repeated or nested extraction requests. Existing
`extract` and `extract_compressed` retain their signatures and behavior.

For each admitted owned extraction, reserve compressed input bytes as read
bytes and the declared uncompressed size as both expanded and requested
output allocation bytes. Validate the existing per-entry limit first, then
check all three distinct counters before changing any of them. A failed
admission leaves totals unchanged; decoder/CRC failures retain charges.
The actual decoder output ceiling is the declared size, preventing an
understated directory record from bypassing the reservation. Such malformed
compressed streams may return `ExtractError::TooLarge` rather than the
legacy API's `SizeMismatch`. Stored entries with contradictory sizes are
rejected before copying. Encryption, range, compression method, exact size
and CRC checks remain in force.

This is logical output admission, not allocator capacity, scratch-space,
Zstandard window, CPU or physical memory accounting. The cancellation check
is at the extraction boundary, not inside decoders. Callers still own depth
checks and must reuse one budget; Office and browser/CLI call sites have not
yet migrated. Typed budget errors are separate from extraction errors, but
not yet wired to inspection status. No limits or WASM wire contracts change.

Focused checks (in addition to the 0.25-A gates):

```sh
cargo test -p hexscope-core --all-features zip::extract::tests
cargo test -p hexscope-core --no-default-features zip::extract::tests
```

## 0.25-B — aggregate ZIP metadata inspection

The opt-in `zip::parse_zip_budgeted` passes one budget through the existing
Office property/body/sheet/slide readers, embedded workbook extraction and
its inner metadata reads, Office traces and photographs, ODF detection and
metadata, and AppleDouble reads. The legacy parser still uses its original
per-entry caps and borrowed stored-photo path. The budgeted photo path uses
owned extraction and charges its logical output allocation.

The first typed budget failure is sticky for the metadata operation; later
reads are skipped. The API returns that error rather than a potentially
misleading complete document. Existing per-entry errors still have their
legacy handling. Root archive depth is zero; the existing one-level embedded
ZIP traversal checks depth one before reading the inner directory. This
slice does not introduce recursive traversal, meter structural parsing, XML
allocation, image decoder work, or actual heap usage. No default limits or
CLI/WASM behavior are changed. Partial evidence and status propagation are
follow-up work; no successful result implies exhaustive format coverage.

```sh
cargo test -p hexscope-core --all-features zip::metadata_budget_tests
cargo test -p hexscope-core --no-default-features zip::metadata_budget_tests
```

## 0.25-B — partial evidence without false completion

`zip::inspect_zip_budgeted` returns a `BudgetedZipInspection` after the
root is admitted. It retains the tree, entries and supported findings,
together with the first typed budget limitation. Its `summary()` uses the
existing Core summary and forces incomplete coverage when a limitation is
present, without manufacturing a damage problem. A cancelled root returns
an error before parsing. The existing strict `parse_zip_budgeted` contract
is preserved via `into_result()`, which rejects a resource-limited result.

Independent property, body, ODF and photo findings already read are retained.
If a resource stop interrupts an aggregate stage (sheets/slides, embedded
documents, Office traces, or AppleDouble), discard that stage's findings
rather than report a prefix count as the final total. Earlier findings and
real structural diagnostics remain. The ordinary unrestricted parser keeps
its existing finding order and behavior.

This is an opt-in Core interface. No CLI or WASM wire-format change and no
new default policy. Structural parsing, CPU and actual heap are still not
metered. Other legacy extraction limitations are not newly classified by
this slice. The typed limitation is available on the wrapper, not yet on
the serialized CLI/WASM summary.

Focused regressions: `cargo test -p hexscope-core --all-features zip::metadata_budget_tests`
and the same command with `--no-default-features`.

## 0.25-C — one budget through the document dispatcher

`document::parse_budgeted` admits the root checkpoint once, then reuses the
budgeted ZIP inspection when the shared dispatcher picks an archive. It
returns a `BudgetedDocument` with the parsed document, the first typed
limitation and a summary forced incomplete by that limitation. The unmetered
`document::parse` delegates to the same dispatcher, so the signature order
has one definition and a budgeted call cannot drift from an ordinary one.

Only ZIP metadata reads are metered in this slice: every other format returns
the legacy document with no limitation. Structural parsing, XML allocation,
decoder work and actual heap remain unmetered. No CLI, WASM, wire-format or
default-policy change is introduced; callers still supply explicit limits.
The reduced-feature dispatch test no longer expects ZIP, PDF or WebAssembly
detection when those families are compiled out.

Focused regressions: `cargo test -p hexscope-core --all-features document::tests`
and the same command with `--no-default-features`.

## 0.25-C — measuring before choosing default limits

`cargo run -p hexscope-core --example budget_report -- FILE...` prints what a
complete ZIP metadata inspection asks for under effectively unlimited limits:
read, expanded and allocation bytes, plus any limitation. It is a maintainer
tool, not a policy: it never decides which limits a caller should use.

Measurements on macOS arm64, release build. The small inputs are the committed
fixtures; the two synthetic inputs are described below the table.

| input | bytes | read | expanded | time |
| --- | ---: | ---: | ---: | ---: |
| report.docx | 3 696 | 1 120 | 2 417 | — |
| all-office-properties.docx | 108 208 | 107 504 | 109 117 | — |
| tracked.docx | 18 637 | 15 824 | 17 527 | — |
| windows.xlsx | 2 436 | 1 263 | 2 522 | — |
| keynote.pptx | 42 166 | 2 626 | 6 916 | — |
| lease.odt | 118 755 | 117 582 | 122 077 | — |
| 100-sheet workbook | 228 153 | 215 284 | 85 013 534 | 0.9 s |
| photo document | 134 220 165 | 134 217 878 | 134 217 878 | 0.1 s |

The workbook has 100 worksheets of about 850 KB of XML each. The photo document
has 16 stored 8 MiB JPEGs and is 128 MiB, the browser input cap.

What the numbers say:

- Stored media is charged about one read and one expanded byte per input byte.
- Spreadsheet metadata can expand far beyond the input: 228 KB became 85 MB.
- Read bytes stay at or below the input for these inputs. Nested or repeated
  reads can exceed it, so a read limit should not be exactly the input size.
- Release-mode work is fast: 85 MB of XML parsed in under a second. An
  aggregate limit guards pathological combinations, not ordinary large files.
- Every measured input fit an effectively unlimited budget. A default is
  therefore a caller policy decision, not a parser requirement.

A limit of the order of hundreds of MiB bounds pathological combinations while
leaving every measured input complete; the exact numbers belong to the caller,
because the browser caps input at 128 MiB and the CLI at 512 MiB.

## 0.25-C — default caller limits

The browser and the command line now pass explicit aggregate limits to
`document::parse_budgeted` for ZIP metadata:

| caller | reads | expanded and allocation | depth |
| --- | ---: | ---: | ---: |
| browser | 256 MiB | 512 MiB | 1 |
| command line | 1 GiB | 2 GiB | 1 |

The browser input cap is 128 MiB, and the measured 100-sheet workbook expanded
to 85 MB, so 512 MiB leaves measured large documents complete. The command
line admits inputs up to 512 MiB and keeps the same multiple. Depth one is the
existing embedded-archive traversal.

A file that reaches a limit is reported incomplete (partial), not damaged;
findings already read are kept. Non-ZIP formats, clean copies and repairs stay
unmetered. The counters are cumulative requests, not heap or peak memory.
