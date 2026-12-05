# Performance baseline

Source: successful branch-push CI run [45529398110](https://github.com/MykytaStel/hexscope/actions/runs/45529398110), PR #208, Linux runner, gzip -9c. These are compressed transfer bytes, not memory usage.

| Module | Baseline bytes | CI limit |
| --- | ---: | ---: |
| media | 176422 | 178000 |
| pdf | 227779 | 229500 |
| docs | 238387 | 243000 |
| audio | 166766 | 168000 |
| raster | 214454 | 216000 |

The docs ceiling rose to 243000 in 0.25-B: aggregate ZIP metadata accounting added 1122 gzip bytes on CI (239831 at #264, 240953 at #265). The 2047 bytes above that measurement cover the partial-evidence wrapper (#266); re-measure before raising it again.

The pdf ceiling rose to 229500 in 0.25-C: the shared document dispatcher adds 99 gzip bytes to this family (229096 before the defaults, 229195 after). The 305 bytes above that measurement are headroom for the next change.

Run `pnpm build` then `pnpm perf:size --check` (or `pnpm perf:size --json`) to collect comparable candidate evidence. Vite's gzip estimate is not the CI measurement. That slice included no budget increases.

Memory changes are structural, not measured RSS claims: released presentation allocations can be reused by the WASM allocator, but linear memory does not shrink; the sparse movie view still reserves the full logical file length. Measure physical-device peak memory and repeated open/clean/back cycles before claiming improvements in RSS or larger supported files. Documents not prefetched must be opened online once before offline use.

## Local candidate evidence, PR #209

Reported by the maintainer after passing tests on macOS, using `pnpm perf:size --check`:

| Module | gzip bytes | Headroom |
| --- | ---: | ---: |
| media | 176174 | 1826 |
| pdf | 228317 | 683 |
| docs | 238709 | 1291 |
| audio | 166611 | 1389 |
| raster | 213401 | 2599 |

Do not treat cross-platform differences as measured binary-size savings. PDF has the smallest margin. The next compact-range slice is TypeScript-only; retest the web bundle and existing gzip gates.

## Reproducible benchmark suite (after #213)

The former full logical movie buffer and 256 MiB search prefix have since been replaced by compact transfers and bounded read windows. The previous size table remains historical evidence, not a current memory baseline. See [performance-suite.md](performance-suite.md) for collection, comparison and limitations. Do not infer RSS from transfer size or WASM linear capacity.

## Local named-profile evidence, PR #215

Maintainer macOS production profile: PDF 564355 raw / 228317 gzip, code payload 485674, data payload 73228, 2289 defined functions. Documents 585797 raw / 238709 gzip, code payload 496651, data payload 84556, 2008 defined functions. Named diagnostic code payloads match production. Largest PDF bodies: parse_with 32380, clean_pdf_with 18468, exif::parse_tiff_at 14799, page::walk_stream 11120. These are raw body sizes, not marginal gzip contributions.

First candidate: PDF writer direct decimal encoding and in-output JPEG metadata blanking. Existing PDF output, redaction and verification tests must pass. Measure all five production gzip sizes and compare Node WASM latency on the same environment before claiming a saving. The 683-byte PDF headroom is not increased. This candidate does not address parse_with yet.

## Shared EXIF value decoding candidate

The named PDF and Docs profiles both identified exif::parse_tiff_at at 14799 raw body bytes. Borrow raw value slices, avoid allocating vectors for scalar lookups, share numeric and fraction decoding, and isolate IFD traversal/rendering from the TIFF entry point. No change to supported tags, value text, full-value bounds or thumbnail parsing. Inlining changes are a size experiment, not measured savings: compare all five compressed binaries and named profiles, and revert boundaries that increase size or harm latency. Existing parser/cleaner/independent evidence tests remain mandatory.
