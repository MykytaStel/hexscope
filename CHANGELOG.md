# Changelog

What changed in each version of hexscope — the website, the command-line
tool and the crates share one version number. Newest first. The format is
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/): until 1.0, a minor version may
change what the CLI's JSON says. How a version is made: [docs/releasing.md](docs/releasing.md).

## [Unreleased]

What is merged but not released yet is in [`changes/`](changes/), with one
file per change; `node scripts/changelog.mjs` shows how it will read here.

## [0.25.0] — 2026-12-05

### Changed

- **Very large Office documents and archives stop at an aggregate metadata limit**: the page admits 512 MiB of expanded metadata and 256 MiB of reads per file; the command line admits 2 GiB and 1 GiB. A file that reaches a limit is reported incomplete, not damaged, and findings already read are kept. Typical documents are far below these limits.

## [0.24.0] — 2026-11-28

### Added

- Enforce the compact movie transfer contract in the existing browser long-video workflow, including actual backing-buffer size and logical-size preservation.
- Deterministic 8 GiB logical movie stress cases covering compact metadata, original offsets, entropy read limits, concurrent page loads and retained-cache ceilings without allocating the logical media.
- CI capability checks against actual generated WASM modules, including enabled/disabled family dispatch, shared parser ABI, raster isolation, and flattened tree consistency.
- Structural WASM binary profiling for all production families with section accounting, largest bodies, optional names, memory declarations and exact gzip transfer measurements.
- Isolated named diagnostic builds without overwriting the deployed assets.
- Regression tests for binary boundaries, imported function indices and anonymous symbol reporting.
- Separate reproducible browser and Node WASM performance runners with versioned JSON evidence.
- Median-based comparison with explicit environment and workload compatibility checks.
- Sparse movie transfer invariant, repeated opens, batch reader observations and direct WASM linear memory snapshots.

### Changed

- Report missing benchmark samples explicitly and fail the opt-in regression gate when evidence availability changes between baseline and candidate.
- Keep intentionally unavailable measurements descriptive, never compare partial medians as complete evidence.
- Centralize the existing five WASM build specifications and compressed budgets, sharing them across production and diagnostic tooling.
- Use locked Cargo resolution for production WASM builds; preserve feature sets, output names and size limits.
- Limit the sum of additional decoded inputs retained by nested browser navigation to 256 MiB, excluding the root; preserve the existing individual limit and nesting depth.
- Drop reloadable parent byte pages after a successful nested open while retaining parser evidence and selection history.
- Validate external archive ranges and exact read lengths before handing compressed bytes to WASM.
- Share a 128 MiB in-flight compressed-read budget across extraction and player selection; release the reservation on success, cancellation or failure.
- Track cancelled parse and image scan requests until the reader acknowledges their completion; do not confuse cancelled promises with idle workers.
- Avoid restarting a recycled worker for a request that was already cancelled.
- Serialize QR/image-analysis jobs in the reader, including film export readback.
- Allow queued cancellation to release work immediately and yield between expensive scan phases.
- Check scan cancellation after an external compressed entry read, before inflating it.
- Yield during large individual entropy windows rather than only between windows.
- Preserve histogram state across bounded chunks and choose conservative CPU time slices from coarse concurrency hints.
- Retain exact entropy values, sampling policy and cancellation semantics.
- Cancel obsolete interactive QR and film-clue analysis on workspace transitions and retry interrupted scans on return.
- Guard asynchronous findings and film-card publication by the owning navigation request.
- Stop archive image candidate discovery at the existing 30-picture limit.
- Detach hidden viewer models and dispose cached archive views when returning to the batch list.
- Release picture panel references and invalidate stale JPEG rendering results, including when the same model is revisited.
- Exercise batch return and reopen in browser regression tests.
- Release deferred media caches when files are replaced, removed from nested navigation or abandoned by stale parse results.
- Prevent pending Blob reads from repopulating retired caches without bypassing concurrent-read limits.
- Keep retained parent documents and parser evidence intact.
- Flatten the per-node spatial index into two typed arrays with no per-leaf index allocation.
- Reuse child offsets and temporary sibling storage; preserve exact byte ownership and overlap behavior.
- Adapt optional sparse media cache and batch reader retention to coarse device-memory hints, conservatively treating unknown memory as a middle profile.
- Avoid redundant LRU map mutations for consecutive bytes on the most recently used page.
- Keep input admission, findings, verification and all format limits unchanged.
- Scan WASM data/debug paths once in forward order rather than rescanning for absent home-directory prefixes after each candidate.
- Reject oversized usernames before allocating and bound path-preview scanning to the displayed 60 bytes.
- Preserve existing path findings, ordering, placeholder exclusions and preview text.
- Read DEFLATE extra bits in byte-sized chunks instead of bit-by-bit iteration.
- Index the Huffman prefix table in the stream's low-first bit order, moving bit reversal from decoding to table construction.
- Preserve exact traced code values, bit offsets, output budgets and malformed-stream errors.
- Reuse valid UTF-8 decompression buffers for Office XML metadata and reuse the Word document body for link and tracked-change analysis.
- Count comment tags without retaining a vector of every matching tag, and reuse the tag search prefix within list scans.
- Borrow validated stored ZIP entries for embedded Office and OpenDocument photo inspection instead of allocating an additional full entry buffer.
- Preserve the owned extraction API and all CRC, encryption, declared-size and range checks; compressed entries still decode into owned storage.
- Reuse the same indexed PDF structure and decryption path for page text, page pictures, QR picture/shape discovery and JPEG redaction previews without repeating the full-document findings walk.
- Keep full metadata, historical text and blackout checks on the primary parser, attachment lookup and cleaner paths.
- Borrow bounded EXIF value bytes and decode scalar numbers without temporary vectors.
- Share numeric and rational decoding across metadata display and fact collection.
- Separate TIFF traversal and rendering for measurable code-size attribution; preserve full-value range checks.
- Write PDF object headers and cross-reference fields directly into the output with a shared decimal encoder, avoiding temporary formatting strings.
- Blank JPEG metadata in the already-owned PDF output rather than copying the entire JPEG into a separate temporary buffer.
- Reject offsets that cannot fit a classic cross-reference entry and avoid object-number arithmetic overflow.
- Stream embedded signature searches in large movies using bounded 1 MiB windows instead of a full prefix allocation.
- Share header and end-marker validation across contiguous and Blob-backed sources.
- Preserve original offsets, scan limits, and cancellation; reject short reads and truncated signature headers.
- Terminate and replace the actual WASM worker on fatal parser errors, instead of clearing its module cache.
- Release idle batch readers at queue boundaries and after bounded work.
- Ensure temporary parser objects are freed on exceptional paths.
- Large movie inspection now transfers compact metadata instead of allocating a full logical file buffer.
- The hex viewer loads deferred media through a bounded page cache; unknown bytes remain visibly unknown.
- Search, comparison, byte inspection, size reporting and signature discovery use original offsets.
- Map known movie ranges directly from compact metadata for entropy analysis.
- Avoid allocating a list of every unread chunk in comparison queries.
- Distinguish unread bytes from zeroes in comparison previews.
- Reduce repeated full-buffer copies during cleaning and release redundant WASM presentation arrays after transfer.
- Avoid writing through omitted movie media pages; bound non-media allocation before inspection.
- Avoid speculative document downloads on slow, memory-constrained or unknown devices.
- Provide a local gzip size report using the unchanged CI budgets.

### Fixed

- Keep the landing header within narrow screens while a window is being narrowed: the language and theme controls no longer push it past the edge in the moment before they move into the menu.
- Report split ZIP archives, incomplete directory reads at the entry limit and inconsistent directory counts as partial inspections instead of complete, without relabeling unsupported conditions as corruption.
- Reject ZIP64 end records with inconsistent lengths and missing or truncated ZIP data descriptors; guard local-header offset arithmetic against overflow.
- Explain the new PNG header, terminator and HEIF item-storage errors instead of falling back to a generic sentence.
- Avoid growing the PDF module for SVG validation: duplicate attributes and policy kinds reuse the sort the module already links instead of adding a string hasher and a second sort.
- Report extra SVG roots, text or CDATA outside the document element, unterminated CDATA and malformed attribute framing as damaged, including in compressed SVGZ drawings.
- Check TIFF table value sizes and offsets before use, including on wasm32, and accept image dimensions only from single unsigned SHORT or LONG values.
- Bound GIF colour tables and pixel ranges to the loaded file, report missing LZW framing and avoid copying compressed frame payloads just to count them.
- Keep WebP chunk payloads, padding and extended-header fields within their declared RIFF boundaries; report truncated framing and unread chunks as errors instead of silently accepting them.
- Detect missing, duplicate or misplaced PNG IHDR chunks and nonempty IEND payloads; preserve the first header instead of silently replacing it.
- Mark JPEG metadata inspection partial when ICC APP2 fragments cannot be assembled or exceed the existing inspection limit.
- Report unread PNG text metadata as damage when its keyword separator, compression method or iTXt flag prevents interpretation.
- Reject out-of-width PDF cross-reference subsection indices and generation numbers, retaining incomplete inspection evidence.
- Refuse external HEIF data references, overflowing offsets and direct item extents outside their storage range rather than interpreting unrelated local bytes as metadata.
- Report a missing or truncated EXIF/TIFF next-IFD pointer even when every declared entry fits.
- Reject out-of-width and overlong WASM LEB128 encodings while preserving valid padded unsigned and signed operands.
- Check function-index arithmetic and retain damaged-section reporting.
- Validate XLSX hidden column bounds and checked aggregate counts; preserve hidden-column evidence and mark incomplete inspection on malformed ranges instead of overflowing or reporting invented exact counts.
- Preserve the parse tree node-limit error through later label, range and value updates.
- Avoid traversing a subtree when grafting without a mapping after the tree budget is exhausted.
- Route RF64, BW64 and big-endian RIFX WAVE to the existing audio WASM build.
- Respect QuickTime's non-ftyp first-box signatures before PDF or ZIP detection, matching core format priority.
- Reject overflowing ZIP ranges and unrepresentable embedded offsets.
- Preserve the last byte of unterminated media box strings and validate box boundaries.
- Stop on unsupported HEIF location versions and oversized location tables rather than silently clipping them.
- Show an explicit partial-inspection warning instead of a healthy verdict when checks are incomplete.
- Name MP3, FLAC and Ogg correctly when their extensions do not match.
- **Reject malformed zlib window declarations.** A header with an invalid
  window size is rejected even if its header checksum is correct.
- **Distinguish truncated gzip trailers from extra data.** The gzip reader
  now reports the correct framing failure internally.
- **Reject over-budget ZIP entries before decoding.** Entries declaring an
  expanded size above the caller's budget no longer start decompression.
  Actual expanded length and CRC checks remain in place.
- **Validate the entire zlib frame.** Reject extra bytes before the Adler-32
  trailer and back-references exceeding the declared window.

## [0.23.0] — 2026-11-17

### Added

- **Return from a source byte to the result you followed.** The workbench keeps
  the originating section, scroll position and keyboard focus, with a single
  return action in the selected-part inspector. On phones, that action stays
  available in the compact inspector row without opening its full details.
- **Move to a parent part from the selected path.** File-path crumbs now
  select the parent in the structure and byte views, with touch-sized targets.
- **Load analyzer extras on demand.** The compression demo loads when opened;
  the byte legend loads only when someone opens the byte view.

### Fixed

- **Align the open-file header.** The filename, file type and read status now
  share a centered line, matching the logo and controls on desktop and mobile.
- **Quiet the phone navigation.** View and tool choices use clear text labels
  without decorative icons, so the compact controls share one alignment.
- **Reduce duplicate finding navigation on phones.** Category jumps stay
  available as compact text links instead of wrapping into another row of
  pill-shaped controls.
- **Remove a repeated file-health label.** The section heading now names its
  health finding once instead of repeating it on the next line.
- **Remove a repeated phone-inspector heading.** The compact row already names
  the selected part, so expanded details start directly with its file path.
- **Correct the Ukrainian file status.** “Read” now says «Прочитано» in the
  header.

## [0.22.0] — 2026-11-15

### Changed

- **See the read status beside the file name.** The header distinguishes a
  complete supported-format read, a partial check and a file with no format
  parser. Select the status to jump to the explanation and any unchecked
  areas.
- **Scan findings by what to do next.** The summary separates issues to check
  before opening or sharing, personal information, and coverage or format
  notes. A compact index jumps between groups. Incomplete checks open on their
  unchecked evidence, and new asynchronous findings appear in the right group.
  Each finding still leads to its source in the structure or bytes.
- **Read format inspectors as one result screen.** Metadata, document maps,
  PDF tools, photo scan clues, HEIF/AVIF maps and technical details now share
  a card hierarchy, spacing scale and responsive layout while keeping their
  format-specific controls.
- **Make the Content view show file content.** PDF page navigation, office
  document maps and visual photo-scan clues stay available in that view, and
  navigation scrolls directly to the relevant inspector while it loads. Map
  view similarly targets its loading or ready file map.
- **Make evidence filtering easier to trust and use.** Category counts include
  the file properties they represent, empty filters cannot be selected, and
  screen readers hear how many results remain after a search or filter change.
- **Keep byte evidence reachable on phones.** Following a finding to a byte
  range selects its containing part as well as the range, so the mobile
  inspector opens with the matching file context.
- **Keep clean-copy focus on the result.** The primary action reports its
  in-progress state, respects reduced motion, and moves keyboard focus to the
  completed result or retry action when it finishes. Workspace navigation
  also skips animated scrolling when reduced motion is enabled.

## [0.21.0] — 2026-11-15

### Changed

- **See file analysis move through clear stages.** The browser reports progress
  while it reads a file in bounded chunks, loads its format reader, analyzes its
  structure and prepares findings. Reading can be cancelled between chunks,
  and a pending reader load can be stopped before parsing starts. The cancel
  control is disabled during synchronous WebAssembly work that cannot safely
  receive a stop request. Existing file-size limits, local-only processing and
  partial-read labels are unchanged.
- **See findings before the byte map is ready.** For ordinary full-file inputs,
  the parsed findings appear first while the browser builds the entropy map in
  short idle slices. Map progress is visible, and the work can be cancelled and
  restarted without reopening the file. Large movies retain their existing
  range-based reader and progress stages.
- **Keep the optional entropy inspector responsive.** Its 400-region overview
  now computes in short background slices, preserves the previous bounded
  samples, and exposes progress, cancel and retry. The graph can be explored
  with keyboard arrows, Home, End and Page Up/Down, with the current byte and
  entropy value announced to assistive technology. Closing the panel or leaving
  Bytes stops computation; returning starts a fresh calculation.
- **Navigate the main file map without a pointer.** The whole-file scrollbar
  now responds to arrow keys, Page Up/Down, Home and End and announces its
  current byte offset.

### Fixed

- **Warm optional document readers after opening a photo.** The worker now
  decides whether to prefetch them before transferring the input bytes to the
  page, so the check still sees the original file data.

## [0.20.0] — 2026-11-15

### Changed

- **PNG, PDF and ZIP analysis spend less time on compressed data.** On local
  native synthetic benchmarks versus 0.19.0, a 10.3 MB PNG read improved by
  about 41%, a PDF with 4 MiB of compressed XMP by 50%, and extracting plus
  verifying a 10 MiB ZIP member by 74%. These measurements do not establish
  gains on physical phones or every format.

## [0.19.0] — 2026-11-11

### Added

- **Verify a copy receipt in the browser.** Choose the copy and its JSON
  receipt to check their SHA-256 match locally. The result distinguishes
  mismatches, invalid receipts and missing fingerprints. Copies above
  10 MiB can be checked with the CLI.
- **Choose a PDF picture for local OCR.** Select an extracted image on the
  page, preview where it appears and recognize its text. Check each suggested
  area before adding it to the redaction.
- **Check a whole batch against one publication profile.** Import the same
  profile JSON used by the CLI or enter finding codes in the browser. Filter
  the list to blocked or unchecked files and retry failed reads with the
  same rules.
- **Check the copy against the publication profile.** After checking rules on
  a source file, make a clean or redacted PDF copy to see whether its actual
  bytes pass the same rules. Copies above the browser verification limit stay
  unchecked. Blocked findings on the source link to their evidence when available.
- **Plan changes before making a copy**, with observed finding kinds from the shared Core removal contract, separate from proof that an output was cleaned.
- **Local publication profiles** in the Web and `hexscope policy PROFILE.json PATH...`, with portable JSON rules and a shared Core evaluator. `hexscope plan PATH...` exports value-free preflight reports.
- **Finding origin paths and differing stored fields**, with links to real source nodes and no inference of tampering.
- **Copy publication packages** containing the copy, value-free receipt and a small HTML summary; batch ZIPs also include the summary.
- **Opt-in local English/Ukrainian OCR** for image redaction and a PDF page's first extractable picture. Suggestions require manual confirmation; the engine and models load from the same site, without uploading images.
- **A damaged-sample laboratory** that demonstrates CRC damage without changing the person's file.

### Changed

- **Keep file inputs consistent with the current theme.** File pickers use the same control styling and touch target size as the rest of the interface.
- **Keep every evidence filter visible on narrow screens.** Filter buttons wrap onto additional rows instead of extending beyond the visible area.
- **Whole-file reading has explicit budgets:** 128 MiB in Web, 512 MiB in CLI; supported large movies retain sliced inspection. The shared tree stops allocating after 500,000 ordinary nodes and records an incomplete-read error.
- **Long operations recover through worker deadlines.** Unresponsive cancelled parses are discarded after a short grace period; late replies cannot replace a newer session.
- **Comparisons explain changed finding values** and distinguish byte differences from proof of visible-content preservation.
- **Photo area editing supports Redo**, with bounded undo history and keyboard controls.
- **Group sample files by format.** The example list now shows each extension
  once as a heading, with the matching files below it.
- **Make WAV metadata easier to inspect.** A short Additional fields section
  opens automatically, and spacing around metadata groups is tighter.
- **Translate the remaining guide and start-page labels into Ukrainian.**
- **Fit action labels to their buttons.** Long translated labels can wrap, and
  film-scan actions no longer reserve unnecessary width.

### Fixed

- **Comparison workers ignore progress messages** until a terminal result, report failures and release overdue workers.
- **Audio formats can produce verification receipts** consistently in Core and Web.
- **Ukrainian PDF revision text preserves “one”** instead of displaying an incomplete phrase.
- **Keep findings and evidence filters available on the Metadata view.**
- **Make “Find in file” reach collapsed metadata.** The containing sections open
  before the matching field is brought into view and focused.
- **Make browser Back and Forward restore the inspected file.** Switching
  workspace tabs updates the current history entry instead of adding stale
  entries for every tab.
- **Make the hexscope logo return to the start page from an open file.**

## [0.18.0] — 2026-11-10

### Added

- **Inspect RF64 and BW64 WAVE files.** The parser reads the mandatory first
  `ds64` chunk and resolves 64-bit form, data and table sizes with checked
  bounds and a 4,096-entry limit. Audio is not decoded or played; BW64 XML and
  channel metadata remain unread, and neither format inherits WAV clean-copy
  support.
- **Inspect big-endian RIFX/WAVE files.** The parser reads form and chunk
  sizes, supported WAVE format fields, INFO item sizes and selected Broadcast
  Wave numeric fields. RIFX remains read-only, undecoded and unplayed; it does
  not inherit the verified WAV clean-copy capabilities.
- **Make a clean copy of a fully inspected WAV recording.** The copy removes
  complete WAVE INFO and Broadcast Wave metadata chunks while preserving the
  format and audio data byte for byte. Removing Broadcast Wave also removes
  its timing, loudness values and coding history; unsupported or incomplete
  chunks keep the file read-only.
- **Read BZIP2- and Zstandard-compressed ZIP entries in the CLI.** Extracted
  data remains subject to the output limit, recorded size and CRC checks.
  Zstandard decoding accepts sequential frames with windows up to 128 MiB;
  dictionary frames are unsupported. The browser keeps both methods unread
  until they fit separately loaded WebAssembly modules.

### Changed

- **HEIF item-location fields explain all three storage methods:** the
  structure view describes bytes stored in the file, in `idat` data, or in
  another item, and states which referenced ranges remain unread.
- **Inspect more HEIF item locations.** Construction method 2 maps an explicit
  requested range through its 1-based `iloc` reference into a local item, even
  when that item has several explicit `mdat` or `idat` extents. A range must
  stay inside one source extent; ranges crossing a boundary, chained or
  external references, and implicit lengths remain unread. The parser does not
  copy or decode the image payload, and clean-copy behavior is unchanged.
- **Inspect embedded ICC profiles in images.** Supported profile blocks now
  expose their header and tag structure, and photo details link to the stored
  profile. Film Lab also recognizes TIFF profiles. This reports profile
  structure and presence; it does not apply or validate colour transforms.
- **Explain PNG IHDR method values.** Compression, filter and interlace fields
  keep their raw values and show recognized meanings; compression method 0 is
  identified as DEFLATE, and undefined values remain explicit.
- **Make the file inspector easier to scan.** Primary file views are grouped
  separately from technical inspection and tools. Additional metadata and long
  values stay folded until requested; deliberate filtering reveals matching
  fields, and repeated numbering is removed from the support page.
- **Keep byte and DEFLATE views readable.** Canvas colours resolve the active
  light or dark theme before drawing, the compression player fits narrow panes,
  and its controls have Ukrainian labels.
- **See how AES-encrypted ZIP entries are configured.** The archive view reads
  WinZip AES version, key strength and the compression method from the `0x9901`
  extra field, and compares those recognized fields in the local header and
  central directory. Additional extension bytes remain uninterpreted, and
  encrypted file data is not decrypted or opened.

### Fixed

- **Hear when PDF picture checks finish.** Progress and read results are now
  announced politely to screen readers.
- **Keep Compare available on phones.** The More menu stays open while the
  system file picker is pending or cancelled, then closes after a file is
  selected so the comparison can open.

## [0.17.0] — 2026-11-09

### Added

- **Try the audio structure inspectors locally.** The sample picker includes
  synthetic MP3, FLAC, Ogg Vorbis and Ogg Opus metadata structures. They
  contain no encoded audio or personal metadata.
- **Preview SVG drawings safely on-device.** An opt-in static preview removes
  scripts, event handlers, embedded HTML, styles and external references before
  the browser renders a bounded uncompressed SVG. The preview does not alter
  the source file; compressed and oversized drawings remain structure-only.
- **Read media and code structure by family.** Video files group tracks and
  stored timing; audio files group tags, pictures, stream blocks and incomplete
  parts; SVG groups scripts, references and embedded images; email groups
  sender and route clues, authentication claims, links and attachments; WASM
  shows imports, exports and debug references. These views do not decode or
  play media, execute code, verify email claims or visit links.
- **See what a document package contains.** Office, OpenDocument and EPUB
  entries are grouped by purpose with local filtering, sizes, compression and
  clear states for encrypted, incomplete, unsupported or unopened parts.
  Legacy Office and RTF views explain where their content inspection differs.
- **Follow PDF pages and structure together.** Page text status, parser
  findings, page objects, supported pictures, attachments, forms and document
  actions are grouped in one local navigator. Encrypted page content remains
  unchecked, and the view states that text inspection does not include OCR.
- **See image properties apart from metadata.** Pixel dimensions, PNG encoding,
  orientation, colour profiles, frame counts and auxiliary-image markers are
  shown where available, with source links to parser nodes. The view does not
  imply that auxiliary images or animation frames were decoded.
- **Search and filter findings in one evidence panel.** Privacy, metadata,
  attachments and unchecked parts can be filtered locally. Findings link to
  parser nodes, deferred media links to their byte ranges, and read status
  comes from the parser's coverage result.
- **Inspect WAV recordings.** Hexscope maps RIFF/WAVE chunks and reads
  supported INFO and Broadcast Wave metadata. Audio stays undecoded and
  read-only; a synthetic WAV sample is available in the browser.

### Changed

- **Make evidence controls easier to tap.** On touch devices, source links, filters, search fields and disclosure rows in the inspectors have 44-pixel targets, including wrapped labels.

### Fixed

- **Describe unknown formats accurately.** Hexscope no longer implies that an
  unrecognized file has no EXIF metadata; it says structural metadata could
  not be checked and does not offer a clean copy it cannot safely rewrite.

## [0.16.0] — 2026-11-09

### Added

- **Find an affected file from its private batch report.** The on-device list shows the same stable row numbers as the exported report, links to visible problem rows and lets a person jump to any row; names and paths stay out of exports.
- **Filter a batch from its format coverage.** Select a format in the coverage summary to focus the file list; the batch-wide totals stay visible, and one control clears the filter.
- **Export complete batch coverage when no file could be read.** The CSV includes an all-files total row so the unread count is visible even when no format was recognized.
- **See the large-copy read-back limit before cleaning.** Copies are still available above 10 MiB, while findings that could not be read back remain marked **Not checked**.
- **Explore a file through a map of its byte layout.** The HEIF view also shows primary, derived, tile, thumbnail, auxiliary and metadata items, their references, and available source-byte links. AVIS files show a bounded timing timeline without claiming to decode or play their frames.
- **Search for possible embedded files without freezing the page.** Signature scans yield, can be cancelled, stay within one total byte budget and a 100-match limit, and say when bytes were not checked. Manual media reads stay local; a signature match is described as a candidate, not a verified attachment.
- **See the parser's coverage status beside each file.** Complete, partial and unsupported reads are distinguished in the file workspace.
- **Manage black boxes on a photo before saving a new copy.** Select, move, resize and remove individual regions, undo the last edit, or clear all regions. The editor warns that it re-encodes the picture and may change animation, HDR or color details; the original stays untouched.
- **See what the PDF redaction preview could read.** Page states show text completeness and extracted pictures, disclose image-read failures and the lack of OCR, and explain that the reconstructed preview may omit unsupported PDF drawing. Failed copy creation restores the controls for another attempt.
- **Save or share batch coverage and diagnostics as CSV as well as JSON.** The CSV files open as spreadsheets, keep the reports' privacy limits, escape spreadsheet formula cells, and are recognized as CSV downloads. Phones that support file sharing can send the CSV directly to another app or Files.

### Changed

- **Compare two images with an interactive visual wipe.** The bounded previews are labelled as browser-rendered; color and HDR differences remain possible, and metadata is compared separately.
- **Group recognized photo metadata by category and link each category to its fields.** The summary counts fields and focuses the relevant details when selected.

### Fixed

- **Export diagnostics for an all-failed batch.** The report controls no longer depend on having at least one readable format.

## [0.15.0] — 2026-11-08

### Added

- **Share or save a private batch diagnostics report** for rows needing attention. Each row contains only its one-based index, detected format and status; raw errors, names, paths, contents, metadata, sizes and timestamps are omitted.
- **Retry failed batch reads** after the batch settles. Completed files remain untouched and are not parsed again.
- **Read and clean bounded `.svgz` drawings** in Core and Web. Gzip integrity is validated and the cleaned copy is read back; compressed input and expanded XML are each limited to 64 MiB, and concatenated gzip members are rejected.
- **Try SVGZ in the Web app.** The compressed Inkscape example is available in the sample picker and the SVG metadata guide, and is generated alongside the SVG sample.
- **Save or share a batch coverage report** as a versioned JSON file with aggregate format read counts, including inputs that could not be read. Phones with file sharing can send it through the system share sheet; saving remains available. The report contains no file names, paths, finding values, sizes or timestamps.

### Changed

- **Avoid duplicate full CI and dependency-advisory runs for same-repository pull requests.** Branch pushes still run the checks; fork pull requests still run them in the base repository.
- **Run dependency advisory scans when manifests change** as well as when lockfiles change. The weekly and manual scans remain available.

## [0.14.0] — 2026-11-08

### Added

- **See complete, partial and unsupported reads by format across a local
  batch**, then focus the list on files that could not be fully checked.
- **Use one shared read-status classifier in the core and WebAssembly**, so
  the browser, CLI and core agree on unknown and incomplete inputs.
- **Keep a clean-copy evidence scorecard in CI.** Complete fixtures and
  focused core tests cover each advertised removal kind; the log prints only
  per-format counts, never metadata values.

### Changed

- **Feedback starts with a file's structure report turned off**, so a person
  must choose to attach it.
- **The feedback form names the details saved with a message**, including its
  language and that no file contents or IP address are stored with it.
- **Only claim MP3 fields the ID3 reader can inspect.** User-defined ID3 text
  remains incomplete, and Vorbis-only location and organization are no longer
  in the MP3 clean-copy contract.

### Fixed

- **The incomplete-read batch filter is translated in Ukrainian**, including
  its count.
- **Clean-copy downloads retain their format type** when the worker returns
  untyped bytes, helping mobile browsers recognize the saved file.

## [0.13.0] — 2026-11-08

### Added

- **See format coverage across a local set of files.** `hexscope coverage`
  groups complete, partial and unsupported reads by format, with input sizes
  and elapsed time. Its JSON report is versioned and contains no file names or
  finding values; the core crate exposes the same typed scorecard.

### Fixed

- **Unsupported files fail the default incomplete check.** A file hexscope
  cannot read no longer lets a default `check` run report success as if every
  input had been inspected. Use `--fail-on none` to report without
  failing.

## [0.12.0] — 2026-11-03

### Changed

- **Follow photo relationships back to the batch.** Mosaic groups now link to
  their files, and the Web and CLI summaries report checked files, unique
  related files and relationship groups. The CLI prints group indexes as
  readable sequences; the value-free JSON report keeps its existing version
  and shape. In a browser batch, selecting a relationship group selects only
  its cleanable photos for verified copies; the rest remain excluded until
  selected in the batch list. Core exposes the evidence type for each group,
  and the CLI names and numbers groups consistently. `mosaic --clean-related`
  can make verified copies of unique group members and records a value-free
  map from original input indexes to the batch receipt.

## [0.11.0] — 2026-11-03

### Added

- **Ogg Vorbis and Opus tags can be removed from complete streams.** Hexscope
  rebuilds affected pages and checksums while keeping compressed audio packets
  byte for byte. Incomplete, multiplexed, unsupported or malformed streams
  remain read-only.
- **Clean copies are tested against damaged files**: a fuzz target and
  property tests make copies of broken HDR photos, MP3 and FLAC files and
  require every copy to read back as the same kind of file, or no copy at all.

### Changed

- **The command line can verify Ogg clean copies.** `clean --verify` reads the
  saved copy back and reports whether supported tags were removed.
- **Batch results announce what finished.** The file summary and clean-copy
  result are available to screen readers, and the main file-to-copy path can
  be completed from the keyboard.
- **Large flat archive folders retain fewer row objects.** The virtual list
  creates rows only when they are visible.
- **File metadata finding words come from one core catalogue**: the page's
  detail labels, category summaries and verdicts, plus the CLI's human
  output, annotations and SARIF descriptions, all use the same stable
  finding codes. JSON keeps the code and value for tools.
- **Verification reason codes define their report groups and default words**
  in a shared table used by both the page and CLI. JSON and saved receipts
  keep the codes without user-facing sentences.
- **Parser problems keep their stable explanation code across interfaces.**
  CLI, JSON, GitHub annotations and SARIF use the same sentence as the page;
  JSON also retains the parser's structural label and byte range.
- **Files stands where you were**: an entry chosen in Structure or Bytes is
  the row Files opens on, in its folder and marked. A folder the archive
  lists as an entry of its own shows that entry's details when you open it.

### Fixed

- **A clean copy that would open as another kind of file is refused.**
  Removing an RTF's information group could bring a "%PDF-" written in its
  text into the place PDF readers look, so the copy opened as a PDF; now no
  copy is made, with the reason, in English and Ukrainian.
- **The file's links no longer run together**: "Report a problem", "Save the
  structure as JSON", "Find files inside" and "Compare with another file"
  have space between them.
- **Film Lab's clipping warning** starts on its own line instead of running
  on from the last percentage.

## [0.10.0] — 2026-11-01

### Added

- **Ogg track chains are read together.** Hexscope now finds Vorbis and Opus tags in each sequential audio stream in a chained file.
- **Select every file that can be cleaned in one step.** Batch results can
  select or clear all eligible clean copies at once, including files hidden by
  the current filter. The control is available in English and Ukrainian.
- **Read and safely clean stacked MP3 ID3v2 tags.** The core inspects each
  consecutive leading tag, keeps byte ranges tied to the correct tag, and
  removes all inspected tags while copying compressed audio unchanged.
  Inspection is capped at 16 tags and 65,536 frames across the chain; files
  beyond the tag limit stay read-only, and frame-limited reads remain incomplete.
- **Make a safe FLAC copy without Vorbis comments or embedded cover art.** Entire picture blocks are removed; other supported metadata blocks and compressed frames stay byte for byte. Files with metadata Hexscope cannot inspect remain read-only. The CLI can verify the copy after writing it; the Web confirms findings on copies within its read-back limit.
- **Clean FLAC files with supported metadata blocks in a batch.** Ogg and FLAC files with uninspected blocks remain read-only.
- **Firefox and WebKit browser checks** cover the analyzer's privacy findings and keyboard-operated clean-copy verification alongside the existing Chrome suites.
- **Ultra HDR clean copies** keep one bounded MPF-listed gain map. The core
  reads the map's photo metadata into the parent file's evidence, preserves
  MPF offsets and both pictures, and removes personal metadata from both JPEGs
  while retaining supported Ultra HDR or ISO 21496-1 settings. The Web explains
  this behavior in English and Ukrainian before the copy is made.
- **Make an MP3 copy without its edge metadata tags.** Leading ID3v2 and trailing APE, ID3v1 Plus and ID3v1 blocks are removed; compressed MPEG audio bytes stay unchanged. The copy is read back, and findings are confirmed removed only when both metadata reads are complete.
- **Clean tagged MP3 files in a batch.** Only formats with a safe clean-copy path are selectable.
- **See text from APE audio tags in MP3 files.** Titles, artists and other bounded text values are shown with their source bytes. Binary items and other tag locations are not inspected, so the result remains partial.

### Fixed

- **Malformed video timestamps no longer panic the core.** Unsigned MP4 version 1 dates are converted without integer wraparound, and unexpected characters in a recorded time zone are handled at UTF-8 boundaries. Values outside the calendar range are omitted from findings but are still scrubbed from clean copies.
- **Validate Ogg pages beyond the tags.** Supported sequential streams are checked for page boundaries, order and checksums through the final page. Damage after metadata, missing end pages and incomplete chains keep metadata marked incomplete; interleaved streams are left explicitly incomplete.
- **Keep keyboard focus in batch controls.** Changing a filter or clean-copy
  selection no longer drops focus when the results list redraws, so keyboard
  users can keep moving through the batch.
- **Homebrew installs the published 0.9.0 release** with checksums from its four platform archives; the tap no longer stays on 0.8.0.
- **Release instructions and roadmap match the published state** and require a fresh package dry run for each release tag.
- **Unknown or incomplete gain-map metadata** now makes cleaning refuse the
  copy; an unrecognized MPF-listed picture is never replaced with blank bytes.
  Core tests verify safe metadata retention and read-back. The synthetic
  iPhone-format fixture does not establish visual behavior on a physical
  iPhone.
- **Batch clean copies no longer include read-only formats.** Audio files, emails and unknown files can still show their findings, but the batch does not offer a copy it cannot make; email attachments can be opened separately.
- **MP3 files with APE tags are marked as partially inspected.** The tag footer is detected even when ID3v1 follows it; unsupported APE content remains unchecked.

## [0.9.0] — 2026-10-29

### Added

- **Browse the files in an archive.** A ZIP gets a Files view: its folders, a filter by name, each entry's size and, beside the list (in a sheet on phones), its method, sizes and Archive Trace with Open and Watch it decompress. Entries are flagged when they are encrypted, compressed in a way hexscope does not unpack, shorter or longer than the directory says, or named to unpack outside their folder (`../`, `/`, `C:\`). Names are shown exactly as the archive writes them, and nothing is unpacked until you ask. A large archive costs the page a few dozen rows, not one per entry.
- **Share the film lab's JPEG straight from a phone.** Once the copy is made and read back, Share JPEG opens the phone's share sheet with that exact file; Save JPEG stays beside it. A dismissed sheet keeps the copy ready, and where a browser cannot share files, or the sheet does not open, the page says to save the copy and share it from Files or Downloads.
- **Pause and resume multi-file reading** on the batch screen; an interrupted file returns to the queue, while finished results stay available.

### Changed

- **Compare and adjust film scans more easily on a phone.** Switch between the full-width original and sharing preview, use a compact crop layout, and find the copy actions together. Picking a film base brings the original back into view; switching previews keeps the adjustments.
- **Understand and act on an archive entry sooner.** Files now explains how to choose an entry, opens its details on phones, and puts Open and decompression actions before the byte trace.
- **Open Film Lab from the overview** when a picture has film-scan clues, without hunting through the rest of the file details.
- **Clean-copy summaries name what was confirmed removed** without implying that everything in the file was checked. The phone overview brings the visual evidence closer to the answer.
- **The DEFLATE player loads when playback is opened.** It remains available offline through the app's existing cache. Closing while it loads cancels playback; if the player download fails, the file stays open and playback can be retried.
- **The file analyzer loads when someone chooses a file.** Browsing the landing page no longer parses the analyzer on an idle timer. Opening a file picker starts loading it, while sample links and files shared to the app still open directly. The full offline cache remains unchanged; this reduces analyzer work before file intent, not total first-visit transfer.
- **PDF and report tools are imported on demand.** Opening a non-PDF does not parse or run the PDF redaction UI, and report/export modules are imported only after the person asks for them. The offline service worker still caches the full app on the first visit so these tools remain available without a connection.
- **Very large movie files use less memory while being inspected or cleaned**, with media bytes kept out of the initial read and clean copies preserved byte for byte.
- On phones, hold a byte briefly to read its details without pinning a selection. A short tap still selects the byte, and moving the finger cancels the peek so scrolling remains natural.
- **SVG privacy checks now cover more embedded photos:** WebP, TIFF, HEIF and AVIF metadata is reported and removed in clean copies, alongside JPEG and PNG.
- **PDFs with repeated page and image references require less redundant work** while preserving reading order and incomplete-document warnings.
- **Expired files shared to the installed app are cleaned up after a normal visit**, even when no new share or app update occurs.

### Fixed

- **Batch results keep partially inspected and unreadable files visible.** The attention filter includes unsupported and incomplete files, and the summary and spoken update say when checks could not finish instead of suggesting every file was read.
- **Office files with conflicting ZIP entry headers no longer produce a misleading clean copy.** Hexscope refuses to rewrite an entry when its local and central records disagree on the name, flags or compression method.
- **Feedback requests are bounded while they arrive.** Oversized bodies are stopped before they can be fully buffered, and simultaneous submissions cannot bypass the daily message limit.
- **Archives with deeply nested paths can open their Files view** without overflowing the browser's call stack while building the folder list.
- **The "What it's made of" bar shows the whole of a large file.** An archive with thousands of entries drew one piece per header and per entry, so the bar showed only the start of the file and the page held two elements per entry. Past 400 pieces, the bar is now drawn at a lower resolution: about 200 equal stretches, each with its colours in proportion, so every byte still counts. Opening an archive of 100,000 entries leaves about 200,000 fewer elements on the page.
- **Byte Tools no longer redraws its entropy strip** when the byte canvas repaints without moving the visible range.
- **Cancelling a large-file read restores the open workspace:** the previous filename and view remain in place, and assistive technology hears that the read was cancelled.
- **SVG drawings with a namespace-prefixed root are recognized** and can be inspected and cleaned like other SVG files.
- **Pausing a batch now stops QR scans and releases temporary PDF resources.**
- **Clipboard image reading handles permission failures** before opening the batch and shows the existing choose-or-paste guidance.

## [0.8.0] — 2026-10-25

### Added

- **Follow a ZIP entry down to its bytes.** Trace it through the central-directory record, local header and compressed data; each step opens the actual range in Bytes, and the existing DEFLATE view opens the decoded content. Missing and truncated ranges are shown as such.
- **Audio tag inspection:** see titles, artists, albums, dates, track details and other tags in MP3, FLAC, Ogg Vorbis and Opus files. The read-only parser keeps each finding linked to source bytes and says when metadata could not be fully inspected; it does not decode or play audio.
- **A clean-copy receipt you can check offline.** After the copy has been read back, save an optional record of what its verification found. It contains no file name, path or metadata values; the CLI can check whether the copy's bytes still match its SHA-256 fingerprint. A match confirms the bytes only, not who made the receipt or whether the file is safe. Batch fingerprints are opt-in; the existing batch receipt stays unchanged by default.

### Changed

- **Email authentication results stay claims from the message.** Hexscope shows SPF, DKIM and DMARC statuses recorded in `Authentication-Results` as unverified claims, including when the header is present but contains no recognized results.
- **Large-video progress works with screen readers.** Spoken updates skip rapid byte-by-byte steps while the visible indicator stays current.
- **Large movie analysis uses fewer temporary byte copies.** The parser keeps offsets tied to the original file while scanning metadata in bounded ranges.
- **Shared files expire after 24 hours.** The PWA keeps a shared group together and accepts up to 50 files and 400 MiB per group.
- **Large video files show reading progress.** You can cancel the read while Hexscope is loading file ranges; the final metadata-parsing step cannot be interrupted.
- **Large files use less memory while they are inspected.** The parser now reuses its owned input buffer for JPEG block analysis, ZIP navigation, and attachment extraction instead of making another full-size copy inside WebAssembly.
- **Large pictures inside ZIP archives and email attachments can be downsampled before QR scanning.** PNG, JPEG, GIF, WebP and BMP dimensions are read from their headers; an unsupported or malformed header keeps the existing browser decode fallback.
- **Large batches do less repeated work while they update.** File counts, filters and visible rows are now prepared together, so large folders cost less CPU on phones as files finish reading.
- **SHA-256 can be calculated with fixed memory.** The CLI hashes large copies in bounded chunks instead of holding a second copy of the file in memory. The browser creates a single-copy fingerprint only when a receipt is requested and the copy is within its existing 10 MiB verification limit.
- **Optional comparisons load on demand.** The comparison tool is downloaded only when a second file is selected, reducing the analyzer's initial compressed bundle by about 2.5 KiB.
- **Unavailable batch fingerprints are explicit.** If a clean copy was written but its requested fingerprint could not be computed, the receipt keeps the copy and records why the fingerprint is absent.

### Fixed

- **Film Scan samples large rasters without repeating a fixed pixel stride.** Sampling is bounded and deterministic, including on 32-bit WebAssembly.
- **Overly complex videos stop safely.** Hexscope explains why instead of falling back to reading the entire file.
- **Byte views stay responsive on fragmented media.** Files with many separated media ranges load only the bytes being viewed.
- **Large-photo QR scans use less temporary memory where the browser supports it.** Images with known dimensions are decoded at the scanner's size instead of first allocating a full-resolution bitmap; the browser keeps the photo's proportions, and the bitmap is released on every exit path.
- **Share a cleaned or edited photo directly from a phone** when its browser supports it; otherwise save a copy with clear instructions for sharing from Files or Downloads.
- **Keep batch sharing available when the share sheet fails or is unavailable**, with controls and results that remain readable on narrow screens.
- **Keep edited-photo actions visible on small screens** and preserve sentence spacing in translated results.
- **A timed-out copy check no longer leaves the reader blocked.** If copy verification exceeds its time limit, Hexscope stops the parser worker and reopens the current file from its local source so the reader can continue. Requests from the stopped worker cannot affect its replacement.
- **Partial ID3 reads are explicit:** unsupported frames and reserved flags no longer make an MP3 look completely inspected, and later supported tags remain visible.
- **ZIP extraction now checks the archive's declared output size.** An entry is rejected when its actual decompressed length disagrees with the central directory, even if its CRC happens to match.
- **Web copy verification recognizes changed values of the same kind.** It no longer reports a replaced metadata value as both removed and unexpectedly present; exact matches are reserved before changed values are paired.
- **Batch copies keep their original file indexes when items repeat.** Naming collisions and receipt rows no longer rely on repeatedly searching the input list.

## [0.7.2] — 2026-10-19

### Fixed

- **`cargo install hexscope-cli` failed on a compiler a few months old**:
  0.7.1 needed a feature only the newest Rust accepts, so Rust 1.94 (March
  2026), for one, stopped with "`if let` guards are experimental". It builds
  again with Rust 1.88 and later, and the crates now say they need 1.88, so
  an older compiler gets a clear message instead. The prebuilt commands and
  Homebrew were not affected.

## [0.7.1] — 2026-10-19

### Added

- **"Clean with hexscope" in the file manager**: `hexscope menu` adds it to
  Finder's Quick Actions on a Mac, to Send to in Windows' File Explorer and
  to the Scripts menu of GNOME Files. It runs `clean --verify` on the files
  picked — each clean copy is saved beside its file — and shows what was
  removed. `hexscope menu --remove` takes it away.
- **Homebrew**: `brew install mykytastel/hexscope/hexscope` installs the
  command built for each release, on macOS and Linux.

## [0.7.0] — 2026-10-18

### Added

- **Tools under the bytes**, as a hex editor has them, in a panel that loads
  only when opened: what the bytes at the cursor read as — 8- to 64-bit
  whole numbers, unsigned and signed, both byte orders, 32- and 64-bit
  floats, a Unix time when it could be one, the bits, the UTF-8 character;
  the SHA-256 of the file and of the part chosen, to copy; and the entropy
  along the file, low where bytes repeat and high where data is compressed
  or encrypted, which goes there on a click. And `@0x1F0` (or `@496`) in
  the find box goes to that offset.
- **What a file of no known format still names**: hexscope reads its text —
  as ASCII and as UTF-16, as Windows programs write it — for home folders
  (`/Users/olena/…`, `/home/olena/…`, `C:\Users\Olena\…`), which name the
  account of whoever made or built it, and for email addresses. A Photoshop
  or Blender file, a compiled program or a database now says so instead of
  only "not read"; on the command line it is listed and can fail a check
  (`account`, `emails`). Shared and build accounts (`Shared`, `runner`) and
  names like `icon@2x.png` are not counted. The small WebAssembly build
  grew by about 2.4 KB for it.
- **A table of what was found on the run's page in GitHub Actions**: GitHub
  shows at most ten annotations of a level for each step, so a folder with
  more findings showed only some of them. `hexscope check` now also writes
  the step summary — a row per file with findings: its format, the kinds it
  gives away and its problems, never their values — with the files it did
  not read counted.
- **A guide to what an SVG keeps**, in English and Ukrainian: Inkscape's
  names and paths, the metadata block, Illustrator's own copy of the
  drawing, embedded photos and scripts, and how to take them out — with
  hexscope, in Inkscape and Illustrator themselves, or with SVGO.
- **SVG drawings**, on the page, on the command line and in the Action —
  what they say about whoever made them, and a copy without it:
  - Inkscape's name for the file, the whole path it was last exported to,
    pictures linked by their path on the author's computer, its version and
    settings;
  - the creator, publisher, title, date, description and keywords of the
    drawing's metadata (RDF or XMP);
  - a comment naming the program, as Illustrator and Sketch leave;
  - Illustrator's own copy of the drawing (`i:pgf`), which can hold layers
    and objects the drawing does not show;
  - photos embedded as base64 with their GPS, cleaned as photos of their own;
  - scripts and event handlers, named and left in place.

  Confirmed removal covers it. A sample is on the home page.
- **A file no other build reads opens with the small one**: a drawing, a
  text file or an unknown file no longer downloads the parser for documents
  (about 238 KB); that one is asked for only by ZIP, Office 97, RTF,
  WebAssembly and email. The small build grew by about 9 KB for SVG.
- **What the command line keeps from version to version**, in one page
  (`docs/cli.md`): its commands and options, the exit status of each, the
  fields of its JSON, SARIF and receipts, every format and kind of finding it
  reports, and the reasons a clean copy's check gives. A test runs the
  command over every test file in the repository and fails when the program
  and the page disagree. `hexscope --help` links to it.

### Changed

- **A file's answer arrives sooner**: the parser every visitor downloads
  first is 15 KB smaller for photos and movies (148 → 133 KB gzipped), 17 KB
  for PDFs and 21 KB for Office files and email. The sentence that says what
  each part of a file is, and where its format defines it, now comes in a
  file of its own once the file is open, for the structure tree, the
  inspector and the structure JSON.
- **`hexscope check` counts the files it does not read**: a folder with
  photos and recordings no longer reads "read 3 files" as if that were all
  of it — the last line says how many were not read and of which extensions
  (`3 not read … (2 .mp3, 1 .html)`), `--all` lists them as "not read"
  instead of "nothing found", and in GitHub Actions they get one notice.

### Fixed

- **The structure tree's tooltips were in English on the Ukrainian page**:
  what each part is now reads as the inspector says it.
- **What a text file or an unknown one is, in Ukrainian**: "Plain text…",
  "This looks like an MP3 recording…" and the list of what hexscope reads
  were shown in English.
- **In GitHub Actions, a saved `--json` or `--sarif` report was broken**:
  the annotations for the files that failed were written into the same
  output, so `hexscope check --sarif > report.sarif` saved a file code
  scanning could not read. With either option they now go to standard error.

## [0.6.0] — 2026-10-16

### Added

- **The command, built for each system, on every release**: Linux (x86-64
  and ARM, static), macOS (Apple silicon and Intel) and Windows, each with a
  checksum and GitHub's signed record of the workflow that built it. The
  GitHub Action at a released version downloads the one for its runner and
  checks both, instead of compiling for a minute or more.
- **What metadata removers leave, measured**: hexscope, ExifTool and MAT2
  cleaned the same 45 files and every copy was read back by both ExifTool and
  hexscope (`scripts/compare-tools.py`, `docs/research/metadata-removal.md`).
  And a kit to measure what messengers take out of a file
  (`docs/research/messenger-study.md`).
- **Two guides**, in English and Ukrainian: what ExifTool, MAT2 and hexscope
  each leave in a file, from that measurement, and what gives away a photo
  from a sensitive place — in its file, in the picture and in how it is sent.

### Changed

- **The analyzer in Ukrainian, all of it**: the parts of a file in the bytes'
  colours, what a file is made of, the details pane and its tools, the way an
  email came, blacking out text and pictures, the keys, finding in a file,
  several files at once, the DEFLATE player and the pictures' captions —
  about 250 lines that stayed in English. Sizes read "105,2 КБ", a verdict's
  list is Ukrainian to its end ("… і ще 4"), and a list's heading names a
  finding in its own case. A new end-to-end test opens every sample and test
  file in every view, makes a clean copy, compares, lists several files, and
  fails on any English word of hexscope's own.
- The photo's facts are on the home page from its first paint; the clean
  copy strikes them once it is checked.
- The home page's top bar and sections share one gutter at every width.
- The film-scan clues show only where a picture has some: a camera's photo
  no longer carries a section saying it has none.
- The row under "Location" is called "Coordinates".
- The home page says "nothing is uploaded" once, and in its other places what
  else is true: it works offline, and the developer tools show nothing sent.
- The README lists every guide, and the crates by the site's version.
- CI's actions are pinned to commits, and Dependabot proposes their updates.

### Fixed

- **A Word 97–2003 document (.doc)** showed and cleaned its property
  streams, but not Word's own record beside them: the dates, the revision
  number and the editing time, the list of who saved it and in which
  folders, and who wrote its comments, with their initials. ExifTool read
  them in a clean copy; hexscope now shows them and blanks them.
- Ukrainian guides close every quote they open and keep the space after a
  name in italics ("EXIF — блоку…"); a test reads each built page for it.
- What a document is made of no longer says "the the document".
- The visitor counter does not count a browser a program drives.

## [0.5.0] — 2026-10-15

### Added

- **Four guides**, in English and Ukrainian: removing EXIF and metadata from
  a photo, removing metadata and the location from a video, removing
  metadata from LibreOffice and RTF files, and telling what type a file
  really is when its name says another. Two new samples go with them: a
  LibreOffice lease and a HEIC photo named `.jpg`.
- **What Office on Windows leaves** is found and taken out of a clean copy:
  the folder Excel last saved a workbook in (`x15ac:absPath`, a path with the
  account's name), the folder of a Word document's template, the printer a
  printer-settings part names, SharePoint's properties kept as custom XML
  (with the names and addresses in them), a picture of the first page, and
  Word's editing-session numbers (`w:rsid`), which tie documents written in
  the same sittings to one another. The test files `windows.docx` and
  `windows.xlsx` are written as Office writes these parts
  (`scripts/make-sample-windows-office.py`).

### Fixed

- **A link to a site under `.com.ua`, `.org.ua`, `.co.uk` and other shared
  suffixes** was compared by its last two labels, so `rozetka.com.ua` and
  `rozetka-sale.com.ua` counted as one site and a lying link went unsaid.
  The registered name now counts the suffixes anyone registers under (106
  of them, Ukraine's regional ones among them) — in
  emails, Word documents and PDFs, and for replies and bounces sent to
  another domain.
- **A clean copy with any hidden finding left in it** — an attachment, text
  under a black box — was called not completely read, and every finding
  went unchecked. Only bytes that were not read make a copy incomplete now:
  damage, and data nothing in the file accounts for.
- **A PDF's clean copy kept its notes, who wrote every comment, and the files
  it carried.** Now notes and their pop-ups go, every other annotation loses
  its author and dates, a highlight the words of its note, and attached files
  go — as in Word's copy. What a person typed or signed on the page stays,
  and so do the files an e-invoice or a PDF/A-3 file names as part of itself
  (`/AF`). Comments, attachments, text under boxes and hidden text join the
  PDF row of the removal contract, with `redacted.pdf` as evidence.
- **An email's "SPF passed"** was believed from any `Authentication-Results`
  header. A result naming a server the message never came through — as
  anyone can type into a message — is now said to be one, as a sign of
  forgery.
- A ZIP with bytes past its end, or in entries nothing points at, was taken
  for completely read; and a PNG's caption, which every copy loses, was said
  to be unchecked.
- A Ukrainian support page drew its ways to give in English: the words it
  draws for itself were only in the articles' dictionary, which a Ukrainian
  page no longer loads.
- The clean copy of an iPhone photo said it looks the same without its HDR
  gain map; on an HDR screen its highlights are less bright, and it says so.

### Changed

- **An article loads a fifth of the stylesheet:** guides, the support page,
  the privacy page and the 404 page wear the tokens, the top bar, buttons
  and links, the dialog "Write to the developer" opens and their own type —
  3.8 KB gzipped in one file instead of the app's 21 KB in three. What every
  page shares is in one place (`chrome.css`, `dialog.css`); about 25 rules
  that never won — the redesign's story type under the story's own, a
  narrow top bar's spacing under the wide one's — are gone. A script
  (`apps/web/scripts/style-diff.mjs`) reads the computed style of every
  element in 940 states of two builds and names what differs: only the
  feedback field's corners changed, which keep their own rounding in
  keyboard focus now. CI holds an article's stylesheet to 6 KB.
- **On a phone the workspace's bar keeps the views of the answer** —
  Overview, Metadata, Content — and the structure and the bytes wait under
  More, which says when one of them is open. On the landing the header's
  Open shows only once the landing's own button has scrolled away.
- **The Structure and Bytes views explain each part in Ukrainian:** the 512
  explanations a reader meets on real files — what a field, a box, a chunk
  or an object is — have their Ukrainian, loaded with the analyzer for a
  reader in Ukrainian only (27 KB gzipped). The corpus test now holds every
  explanation shown for a test file to its translation.
- The WebAssembly builds are 1.4–2.8 KB smaller: three stable sorts of
  their own item types gave way to the one key sort the builds share.
- **What the core says about a file reads in Ukrainian:** about 30 kinds of
  finding written as sentences — tracked changes, attachments, links, signs
  of forgery, hidden text, hidden rows, editing history, what a module asks
  for — and 13 lines of what a clean copy took out were shown in English.
  A test now reads every test file and sample and fails on any sentence a
  reader meets without its Ukrainian; two more hold the page's table of
  file names to the core's, and every public page's head to its own address.
- **An article opens in the reader's language as its own page:** a guide,
  the support or the privacy page in the other language than the reader's
  opens its `/uk/` or English page before anything is drawn, with where it
  was on the page, and the language button opens the other page instead of
  translating this one. Nothing flashes in the wrong language, and no
  article loads the articles' dictionary any more. The app itself still
  switches in place, so an open file stays open.
- The landing says by its button that nothing is uploaded, where it is seen
  first, not only below the demo.
- **Pages load less for a reader in English:** the Ukrainian words are a file
  of their own, loaded only when a page is read in Ukrainian or was written
  in it. A guide now loads about 7 KB of script instead of about 78 KB, and
  the home page about 25 KB less. A Ukrainian guide read in Ukrainian, which
  is translated at build, no longer loads the articles' dictionary either.
- **The home page starts with 18 KB of script instead of about 85 KB:** the
  analyzer that shows an open file is a module of its own, loaded once the
  page is idle or as soon as a file or a sample is asked for. The size budget
  in CI now counts the home page's script and what it preloads, and the
  analyzer on its own.
- `hexscope-raster`, the film lab's codecs, is published with the other
  crates, so `cargo install hexscope-cli` builds the `film` command too.
- Every guide lists all the others, made from one list at build, so a new
  guide is linked from each page at once.
- Search engines get each page's real dates — from its commits, not the day
  of the build — in the sitemap and in the page's structured data, with a
  breadcrumb back to the home page; after a deploy, IndexNow hears only of
  the pages that changed.

## [0.4.0] — 2026-10-13

### Added

- **A file named as another format** — a Word document called `.pdf`, a HEIC
  photo called `.jpg` — is named by the core, so the CLI says it too: what
  the file is and the name that fits, in its output, JSON (`misnamed`) and
  SARIF, and `--fail-on misnamed` fails on it. A document in a ZIP is named
  as what it is: a Word file called `.xlsx`, or a LibreOffice spreadsheet
  called `.xlsx`, is misnamed, and the name that fits is `.docx` or `.ods`,
  not `.zip` — on the site as well, where the line is now in Ukrainian too.

- **RTF documents**: their title, author, who saved them last, company,
  manager, dates, printing date, versions and editing time, the program and
  the template with its path, custom properties, who made the tracked changes
  and wrote the comments, and the text a deletion still holds — Ukrainian
  names in Windows code page 1251 read right. The clean copy leaves out the
  information and the rest, accepts the tracked changes and deletes the
  comments, and is confirmed to have lost them.
- A document's custom properties count among the things it gives away.

- **LibreOffice documents** (.odt, .ods, .odp): who made it and who saved it
  last, when, how long it was edited, the program and the system it ran on,
  who printed it and the printer's name, the template's path, its comments
  and tracked changes — with the text a deletion still holds — the picture of
  its first page kept inside, and the photos in it. The clean copy empties
  its properties and settings, accepts the changes, deletes the comments,
  blanks the thumbnail and cleans the photos, and is confirmed to have lost
  them. Word's tracked changes and the photos in a document are now
  confirmed removed too.

- **Install the app**, from the menu or the footer: where the browser offers
  it (Chrome, Edge, Android) the button asks it; an iPhone or iPad, which has
  no such offer, is shown the three taps to Add to Home Screen. Nothing shows
  where hexscope is installed already.

- **Write to the developer, without an account.** A problem, an idea or
  thanks goes from the page itself — from the footer, the end of every guide,
  or a file's “Report a problem”, which can attach the file's structure
  report (its layout, none of its content) when ticked. What is sent is what
  the form shows; never the file, never an address. Read by the developer
  with `pnpm feedback`.

- **A way to thank the developer**: a support page with ways to help — Ko-fi,
  from anywhere by card or PayPal, once or every month, and a Monobank jar,
  which takes a card from any Ukrainian bank, Apple Pay or Google Pay, shown
  first to Ukrainian readers — and, after the third clean copy, one quiet line
  saying how, closed for good with ×. The repository's Sponsor button leads
  there too.

- Installed as an app, hexscope also opens TIFF files from the computer or a
  phone's share sheet.

- **TIFF.** Scans and camera TIFFs say where they were taken, the camera and
  its serial number, the owner, the time and the software, read by the same
  code as a JPEG's EXIF. The clean copy empties those tags and the EXIF and
  GPS tables where they lie, so every strip of the picture stays where it
  was, and confirmed removal covers it.

- **Guides for what people search.** An EXIF viewer page, how to remove
  metadata from a PDF and from Word, Excel and PowerPoint files, and whether
  a picture says AI made it — each in English and Ukrainian, linked from every
  guide, the home page and the sitemap.

- **An AI-made picture among the samples**: a PNG with the prompt, settings
  and model a Stable Diffusion web UI writes.

- A PNG's clean copy is confirmed to have lost what made it and the prompt
  (`ai`, `prompt` in the removal contract), with a real file as evidence.

- **hexscope.org.** The site moves to its own address; hexscope.pages.dev
  forwards to it, and the canonical links, sitemap and link preview name it.

- **The site in Ukrainian for search engines.** Every page has a Ukrainian
  copy of its own at `/uk/…`, written at build time, so a search in Ukrainian
  finds the guides; the two are linked to each other (hreflang), described as
  structured data (a free web application, articles) and listed in a sitemap
  of both. The site's address is set once (`SITE` in `apps/web/seo.ts`).

- **A page for a wrong address.** A mistyped or old address now gets a real
  404 with a way back to the app and the guides, in English or Ukrainian,
  instead of the app's home page answering for every address.

- Search engines that take IndexNow (Bing, Yandex and others) hear of the
  site's pages after each deploy.

### Changed

- The visit numbers are read only by the site's author, straight from the
  database with `pnpm stats`; the `/stats` page and its key are gone.

- Pages link to each other by the address the host serves them at, the home
  page and the DEFLATE story name their own address, and link previews say
  which language they are in.

- The link preview is a JPEG half the size, so apps that skip large images
  (WhatsApp) show it.

- Browsers that have seen the site come back to it over HTTPS only.

- The home page's title and description say what it is in the words people
  search with — metadata, EXIF — and its structured data lists what it does.

- **A document loads a quarter less.** The parser is built per family of
  files: a PDF fetches 221 KB of WebAssembly instead of 295 KB, a Word file
  or an email 212 KB, a photo 131 KB as before. A new format now grows only
  its own family.

- The home page loads faster on phones: the demo's photo and its facts are in
  the page from the start, so nothing below it jumps when the demo begins
  (layout shift 0.23 → under 0.1), and the archive frames are shown from small
  copies (≈190 KB instead of ≈950 KB) while the originals stay samples.

- In Ukrainian, a list of what a file reveals ends with “і”, and a button's
  name in quotes has no space inside them.

### Fixed

- **Several photos on a phone**: one full-width button makes the clean
  copies and the next shares them all; making them again steps back once
  they are ready. The photo tools fold under “More tools”, the names option
  is only offered for a ZIP, and the receipt is only promised when there is a
  ZIP. In Ukrainian, the whole batch view is translated, numbers agreeing.
- After a clean copy, its check shows only what has something under it: no
  empty “Still present” or “Not checked”.

- Every dialog's × sits in the corner beside its heading, not on a line of
  its own at the left.
- **A photo from an iPhone is no longer said to hide something.** After the
  picture, an iPhone keeps a second one — the HDR gain map — and lists it in
  the file's MPF index. hexscope now reads that index and shows the picture as
  what it is, so the verdict no longer says “Hidden in it”, and the clean
  copy, which still leaves it out, is confirmed clean instead of “not fully
  checked”. Bytes after the picture that no index lists are still flagged.
- A page left open while a new version came out checks its clean copy again:
  the previous version's files stay until the one after, instead of going the
  moment the new one arrives.
- On a phone: no tour over the first result; the clean copy's actions stand
  one under another, all the same size, sharing first; “Find in file” reads
  as a link, leaving one button on the card; the location badge shows the
  place in the summary rather than the bytes; the photo is drawn as sharp as
  the screen; and the keys and tour links leave the footer.
- On a computer, the tour rings the part it is about with a rounded, softer
  outline that its text never touches, and its note stands clear of it.
- In Ukrainian: what a clean copy removed, the files found inside a file, “Save
  it”, the kept orientation, the bytes view's colours and how fast a file was
  read are translated.

- On an English page, a full stop after a link or a bold word no longer
  turns into “it is.”.

- After a clean copy, its card says what its number means: “8 removed —
  nothing is left in the copy”, not a bare 8 over “nothing found”.

- What a file reveals adds up to the headline: four named, “and 4 more”.

- In Ukrainian, the clean copy has one name, and its button fits a phone:
  «Зберегти копію без цих даних».

- Visits to hexscope.org are counted: the counter still waited for
  hexscope.pages.dev, which now forwards there.

- The share card and its sentence name hexscope.org.

- The guides' section numbers are readable in the dark theme.

## [0.3.0] — 2026-10-12

### Added

- **Confirmed clean copies for more files.** Word, Excel and PowerPoint, old
  and new, HEIC photos and videos now say *Removed* for each property they
  lose instead of *Not checked*; photos also confirm the lens, the date, the
  software and the thumbnail. The CLI's `clean --verify` exits 0 when every
  finding is confirmed.
- The coverage table in `docs/verification-coverage.md` is written from the
  core's contract, and a test fails when they differ.
- **Links that open a sample where it matters.** `?sample=photo.jpg&view=metadata`
  opens a view, `&part=GPS IFD` selects a part; the guides' samples use them.

### Changed

- **Metadata is a view of its own:** every field the file has, grouped, the
  extra ones open — the answer and the actions stay on the overview.
- **A status bar under the bytes:** the byte under the pointer on the left,
  the part chosen and the file's size on the right.
- A new link preview in the site's look, and a demo at the top of the README
  (`scripts/make-demo.mjs` records it again).

### Fixed

- The note under the short answer no longer sits on the findings below it.

## [0.2.0] — 2026-10-11

### Added

- **Clean copies are checked.** The copy is read back and compared with the
  original: what was removed, what remains, and what could not be checked,
  in the Web, the CLI (`clean --verify`) and batch receipts. Confirmed for
  JPEG, PNG and WebP photo data and for PDF Info and XMP.
- **Film photo lab.** Scans of film: frame borders and perforations spotted,
  negatives converted with a calibrated film base, rolls processed alike,
  16-bit TIFF output, and a JPEG for sharing that is checked like any copy.
- **Photo privacy mosaic.** Across several photos: the same serial number,
  places near each other, dates in order — what a set gives away that one
  photo does not.
- **Zips made on a Mac** say where each file was downloaded from, with which
  app and when, and its Finder tags (the hidden `__MACOSX` notes). The clean
  copy leaves the notes out.
- **More of what a document says.** Word, Excel and PowerPoint, old and new:
  subject, keywords, description, category, status, manager, custom
  properties, and Microsoft sensitivity labels, which name the organisation.
- **Comments in pictures** (JPEG, GIF, PNG) are shown: a program's stamp as
  the software, anything else as a caption.
- **Ukrainian interface**, with every verdict, piece of advice and clean-copy
  note translated; tests fail when one is missing.
- **Visit counter without tracking.** One empty request a day at most, no
  cookies, ids or addresses, nothing about files; Do Not Track and Global
  Privacy Control are honoured. Daily totals only, read only by the site's
  author with a key.
- The version is shown at the foot of the site and in structure reports.

### Changed

- **New look.** Graphite design, an analyzer with its own navigation on
  computers, tablets and phones, grouped metadata, a clearer comparison, and
  contents beside each guide.
- The landing page shows a real analyzer and real Apollo 11 film scans.

### Fixed

- A Mac's screen recording had its camera, software and date shifted by one
  field.
- Drawings were reported as hidden text: white labels on rounded or gradient
  panels, boxes over a drawing program's shadows, see-through boxes, and
  letters of a word cut off by the page's edge.
- A PDF from macOS with references to impossible object numbers was called
  damaged.
- Clean-copy results no longer claim more than was checked.

## [0.1.0] — 2026-10-02

First published version: the website at hexscope.pages.dev, and
`hexscope-cli`, `hexscope-core` and `hexscope-inflate` on crates.io. Reads
photos, videos, PDFs, Office documents, emails, archives and WebAssembly in
the browser; says what each gives away; makes clean, redacted and repaired
copies; and a CLI and GitHub Action for the same checks in CI.

[Unreleased]: https://github.com/MykytaStel/hexscope/compare/v0.25.0...HEAD
[0.25.0]: https://github.com/MykytaStel/hexscope/compare/v0.24.0...v0.25.0
[0.24.0]: https://github.com/MykytaStel/hexscope/compare/v0.23.0...v0.24.0
[0.23.0]: https://github.com/MykytaStel/hexscope/compare/v0.22.0...v0.23.0
[0.22.0]: https://github.com/MykytaStel/hexscope/compare/v0.21.0...v0.22.0
[0.21.0]: https://github.com/MykytaStel/hexscope/compare/v0.20.0...v0.21.0
[0.20.0]: https://github.com/MykytaStel/hexscope/compare/v0.19.0...v0.20.0
[0.19.0]: https://github.com/MykytaStel/hexscope/compare/v0.18.0...v0.19.0
[0.18.0]: https://github.com/MykytaStel/hexscope/compare/v0.17.0...v0.18.0
[0.17.0]: https://github.com/MykytaStel/hexscope/compare/v0.16.0...v0.17.0
[0.16.0]: https://github.com/MykytaStel/hexscope/compare/v0.15.0...v0.16.0
[0.15.0]: https://github.com/MykytaStel/hexscope/compare/v0.14.0...v0.15.0
[0.14.0]: https://github.com/MykytaStel/hexscope/compare/v0.13.0...v0.14.0
[0.13.0]: https://github.com/MykytaStel/hexscope/compare/v0.12.0...v0.13.0
[0.12.0]: https://github.com/MykytaStel/hexscope/compare/v0.11.0...v0.12.0
[0.11.0]: https://github.com/MykytaStel/hexscope/compare/v0.10.0...v0.11.0
[0.10.0]: https://github.com/MykytaStel/hexscope/compare/v0.9.0...v0.10.0
[0.9.0]: https://github.com/MykytaStel/hexscope/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/MykytaStel/hexscope/compare/v0.7.2...v0.8.0
[0.7.2]: https://github.com/MykytaStel/hexscope/compare/v0.7.1...v0.7.2
[0.7.1]: https://github.com/MykytaStel/hexscope/compare/v0.7.0...v0.7.1
[0.7.0]: https://github.com/MykytaStel/hexscope/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/MykytaStel/hexscope/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/MykytaStel/hexscope/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/MykytaStel/hexscope/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/MykytaStel/hexscope/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/MykytaStel/hexscope/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/MykytaStel/hexscope/releases/tag/v0.1.0
