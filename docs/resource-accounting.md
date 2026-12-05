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
