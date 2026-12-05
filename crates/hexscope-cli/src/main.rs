//! `hexscope` on the command line: what files give away, before they are
//! sent or published — the same reading as the page, on your own machine,
//! for a folder at a time or a CI check.
//!
//! ```text
//! hexscope check [--fail-on WHAT] [--json] [--all] PATH...
//! hexscope clean [--in-place | --out DIR] [--verify [--json]] [--receipt FILE] PATH...
//! hexscope receipt verify COPY RECEIPT.json
//! hexscope repair [--out DIR] PATH...
//! ```

#![forbid(unsafe_code)]

mod batch_report;
mod coverage;
mod film;
mod input;
mod inspect;
mod menu;
mod mosaic;
mod movie;
mod preflight;
mod receipt;

use hexscope_core::Document;
use hexscope_core::clean::{CleanOptions, clean_video_gapped, clean_with};
use hexscope_core::docs::Concern;
use hexscope_core::naming::{Misnamed, misnamed};
use hexscope_core::repair::repair;
use hexscope_core::summary::{Summary, summarize, summary_of};
use hexscope_core::verification::{
    self, VerificationReason, VerificationReport, VerificationSnapshot,
};
use hexscope_core::video::parse_video_gapped;
use std::fmt::Write as _;
use std::fs::File;
use std::io::{BufWriter, Write as _};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "hexscope — see what your files say about you

Usage:
  hexscope check [options] PATH...    what each file gives away, and what is wrong with it
  hexscope plan PATH...              value-free planned changes before making copies
  hexscope policy PROFILE.json PATH... local publication rules (JSON output)
  hexscope coverage [--json] PATH... value-free read coverage by format
  hexscope clean [options] PATH...    save copies without what they give away
  hexscope receipt verify COPY RECEIPT.json  check a receipt's copy fingerprint offline
  hexscope mosaic [--json] [--clean-related --out DIR] PATH... local photo correlations and optional clean copies
  hexscope film --recipe JSON --out DIR [--format jpeg|tiff16] PATH...
  hexscope batch [--include-copy-hashes] --out DIR PATH... verified folder copies and a receipt
  hexscope repair [options] PATH...   save copies of damaged files with what survived
  hexscope redact --text WORDS PATH... save PDFs with WORDS taken out of their pages
  hexscope menu [--remove]            \"Clean with hexscope\" in Finder, Send to or GNOME Files
  hexscope --help | --version

PATH is a file or a folder, read with everything inside it.

check:
  --fail-on WHAT   exit 1 when a file has any of WHAT, a comma-separated list of
                   reveals, hidden, damage, incomplete, oddity, misnamed (a name that says
                   another format than the bytes), or kinds of fact such as
                   location, serial, author, covered (default: reveals,hidden,damage,incomplete);
                   none never fails
  --json           one JSON object per file, one per line
  --sarif          one SARIF 2.1.0 log for all of them, for GitHub code scanning
  --all            list files hexscope does not read, and files with nothing to say

clean:
  --in-place       replace each file with its clean copy
  --notes          also empty Excel's and PowerPoint's comments and speaker notes
  --out DIR        write the copies into DIR (default: beside each file, as NAME-clean.EXT);
                   for a single file, --out can name the copy itself: --out copy.jpg
  --verify         read each written copy back and explain what was removed, remains,
                   or could not be checked
  --json           with --verify, one value-free result per input, one object per line
  --receipt FILE   with --verify and one input, save a value-free, copy-bound receipt
  audio            cleans supported MP3/FLAC tags, complete sequential
                   Vorbis/Opus tags in Ogg, and fully checked WAV INFO/BWF
                   chunks; audio is not decoded or re-encoded

receipt verify:
  Confirms only that COPY has the bytes named in RECEIPT.json; it does not verify
  who made the receipt or certify the file's safety

redact (PDF):
  --text WORDS     black out every place WORDS appear; give it more than once for more
  --out DIR        write the copies into DIR (default: beside each file, as NAME-redacted.EXT)

repair:
  --out DIR        write the copies into DIR (default: beside each file, as NAME-repaired.EXT);
                   for a single file, --out can name the copy itself

menu:
  --remove         take \"Clean with hexscope\" away again

Exit status: 0, nothing to fail on; 1, something to fail on; 2, a usage or file error.
In GitHub Actions, findings are also written as annotations on the files.
What stays the same between versions: https://github.com/MykytaStel/hexscope/blob/main/docs/cli.md

Nothing leaves your machine.";

/// Folders never looked into: tools' own, and dependencies.
const SKIP: [&str; 5] = [".git", "node_modules", "target", ".venv", "__pycache__"];

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => code,
        Err(message) => {
            eprintln!("hexscope: {message}");
            ExitCode::from(2)
        }
    }
}

fn run(args: &[String]) -> Result<ExitCode, String> {
    let Some((command, rest)) = args.split_first() else {
        println!("{USAGE}");
        return Ok(ExitCode::from(2));
    };
    match command.as_str() {
        "-h" | "--help" | "help" => {
            println!("{USAGE}");
            Ok(ExitCode::SUCCESS)
        }
        "-V" | "--version" => {
            println!("hexscope {}", env!("CARGO_PKG_VERSION"));
            Ok(ExitCode::SUCCESS)
        }
        "check" => check(rest),
        "plan" => preflight::run(rest, false),
        "policy" => preflight::run(rest, true),
        "coverage" => coverage::run(rest),
        "clean" => copies(rest, Make::Clean),
        "receipt" => receipt::run(rest),
        "batch" => batch_report::run(rest),
        "film" => film::run(rest),
        "mosaic" => mosaic::run(rest),
        "repair" => copies(rest, Make::Repair),
        "redact" => copies(rest, Make::Redact),
        "menu" => menu::run(rest),
        // A bare path checks it, as the page would.
        _ => check(args),
    }
}

/// The options that take a value, and those that do not, split from paths.
struct Options {
    fail_on: Vec<String>,
    json: bool,
    all: bool,
    in_place: bool,
    notes: bool,
    verify: bool,
    sarif: bool,
    /// What `redact` blacks out, each wherever it appears.
    texts: Vec<String>,
    out: Option<PathBuf>,
    receipt: Option<PathBuf>,
    paths: Vec<PathBuf>,
}

fn options(args: &[String]) -> Result<Options, String> {
    let mut o = Options {
        fail_on: ["reveals", "hidden", "damage", "incomplete"]
            .map(String::from)
            .to_vec(),
        json: false,
        all: false,
        in_place: false,
        notes: false,
        verify: false,
        sarif: false,
        texts: Vec::new(),
        out: None,
        receipt: None,
        paths: Vec::new(),
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--fail-on" => {
                let v = it
                    .next()
                    .ok_or("--fail-on needs a list, such as reveals,damage")?;
                o.fail_on = v
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty() && s != "none")
                    .collect();
            }
            "--json" => o.json = true,
            "--sarif" => o.sarif = true,
            "--all" => o.all = true,
            "--in-place" => o.in_place = true,
            "--notes" => o.notes = true,
            "--verify" => o.verify = true,
            "--receipt" => {
                o.receipt = Some(PathBuf::from(
                    it.next().ok_or("--receipt needs a file path")?,
                ))
            }
            "--text" => o.texts.push(
                it.next()
                    .ok_or("--text needs the words to black out")?
                    .clone(),
            ),
            "--out" => {
                o.out = Some(PathBuf::from(
                    it.next()
                        .ok_or("--out needs a folder, or a name for the copy")?,
                ))
            }
            s if s.starts_with("--") => {
                return Err(format!("unknown option {s}; see hexscope --help"));
            }
            p => o.paths.push(PathBuf::from(p)),
        }
    }
    if o.paths.is_empty() {
        return Err("no files given; see hexscope --help".into());
    }
    Ok(o)
}

/// Every file under the paths, folders read through, in a stable order.
/// Refuse links and traversal errors so a successful scan cannot hide files
/// that were skipped.
fn files(paths: &[PathBuf]) -> Result<Vec<PathBuf>, String> {
    let mut out = Vec::new();
    for p in paths {
        let meta = std::fs::symlink_metadata(p).map_err(|e| format!("{}: {e}", p.display()))?;
        if meta.file_type().is_symlink() {
            return Err(format!("{}: symbolic links are not followed", p.display()));
        }
        if meta.is_dir() {
            walk(p, &mut out)?;
        } else if meta.is_file() {
            out.push(p.clone());
        }
    }
    Ok(out)
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let read_dir = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut entries: Vec<PathBuf> = read_dir
        .map(|e| {
            e.map(|e| e.path())
                .map_err(|error| format!("{}: {error}", dir.display()))
        })
        .collect::<Result<_, _>>()?;
    entries.sort();
    for p in entries {
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let meta = std::fs::symlink_metadata(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        if meta.file_type().is_symlink() {
            return Err(format!("{}: symbolic links are not followed", p.display()));
        }
        if meta.is_dir() {
            if !SKIP.contains(&name) {
                walk(&p, out)?;
            }
        } else if meta.is_file() {
            out.push(p);
        }
    }
    Ok(())
}

/// The groups a summary falls in, for `--fail-on`: its concerns, `reveals`
/// when it gives something away, the kinds of what it gives away, and
/// `misnamed` when its name says another format.
fn tags<'a>(s: &'a Summary, mis: Option<&Misnamed>) -> Vec<&'a str> {
    let mut t = Vec::new();
    if mis.is_some() {
        t.push("misnamed");
    }
    for (concern, name) in [
        (Concern::Damage, "damage"),
        (Concern::Hidden, "hidden"),
        (Concern::Oddity, "oddity"),
    ] {
        if s.count(concern) > 0 {
            t.push(name);
        }
    }
    if !s.facts.is_empty() {
        t.push("reveals");
    }
    if !s.complete || s.format == "unknown" {
        t.push("incomplete");
    }
    t.extend(s.facts.iter().map(|(k, _)| *k));
    t
}

fn concern_name(c: Concern) -> &'static str {
    match c {
        Concern::Damage => "damage",
        Concern::Hidden => "hidden",
        Concern::Oddity => "oddity",
    }
}

fn check(args: &[String]) -> Result<ExitCode, String> {
    let o = options(args)?;
    if o.verify {
        return Err("--verify is available only with clean".into());
    }
    let github = std::env::var("GITHUB_ACTIONS").is_ok_and(|v| v == "true");
    let mut failed = 0;
    let mut read = 0;
    // Files of a format hexscope does not know, by extension: left out of
    // the list, but never out of the count, so a check cannot look complete.
    let mut unread: Vec<(String, usize)> = Vec::new();
    let mut results: Vec<(String, String)> = Vec::new();
    // In GitHub Actions, a row per file with findings for the run's summary
    // page: annotations stop at ten of a level per step, the summary does not.
    let summary_file = std::env::var_os("GITHUB_STEP_SUMMARY").filter(|_| github);
    let mut rows: Vec<String> = Vec::new();
    for path in files(&o.paths)? {
        let failed_to_read = |e: std::io::Error| format!("{}: {e}", path.display());
        let (s, mis) = match movie::read(&path).map_err(failed_to_read)? {
            Some(m) => (
                summary_of(&Document::Video(parse_video_gapped(&m.given, &m.gaps))),
                None,
            ),
            None => {
                let data = input::read(&path).map_err(failed_to_read)?;
                let inspected = inspect::document(&data);
                let mis = misnamed(&path.display().to_string(), inspected.document(), &data);
                (inspected.summary(), mis)
            }
        };
        let mis = mis.as_ref();
        let quiet = s.format != "unknown"
            && s.complete
            && s.problems.is_empty()
            && s.facts.is_empty()
            && mis.is_none();
        // A file of no known format is passed over, and counted, unless its
        // text names someone.
        if s.format == "unknown" && s.facts.is_empty() && !o.all {
            let ext = path.extension().map_or_else(
                || "no extension".to_string(),
                |e| format!(".{}", e.to_string_lossy().to_lowercase()),
            );
            match unread.iter_mut().find(|(e, _)| *e == ext) {
                Some((_, n)) => *n += 1,
                None => unread.push((ext, 1)),
            }
            // The default gate includes incomplete reads. Unsupported files
            // are not listed without --all, but they must still fail that
            // gate so a CI check cannot succeed after skipping an input.
            if o.fail_on.iter().any(|kind| kind == "incomplete") {
                failed += 1;
            }
            continue;
        }
        read += 1;
        let tags = tags(&s, mis);
        let fails = o.fail_on.iter().any(|f| tags.contains(&f.as_str()));
        failed += usize::from(fails);
        if summary_file.is_some() && !quiet {
            rows.push(summary_row(&path, &s, mis, fails));
        }
        if o.sarif {
            results.extend(sarif_results(&path, &s, mis));
        } else if o.json {
            println!("{}", json(&path, &s, mis));
        } else if !github && (!quiet || o.all) {
            print!("{}", human(&path, &s, mis));
        }
        // Standard output holds only the JSON or SARIF asked for, so a
        // report saved from it stays valid.
        if github && fails {
            for line in annotations(&path, &s, mis) {
                if o.json || o.sarif {
                    eprintln!("{line}");
                } else {
                    println!("{line}");
                }
            }
        }
    }
    if o.sarif {
        println!("{}", sarif(&results));
    }
    let not_read: usize = unread.iter().map(|(_, n)| n).sum();
    unread.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let mut kinds: Vec<String> = unread
        .iter()
        .take(5)
        .map(|(ext, n)| format!("{n} {ext}"))
        .collect();
    if unread.len() > 5 {
        kinds.push("…".into());
    }
    let kinds = kinds.join(", ");
    if github && not_read > 0 {
        let line = format!(
            "::notice title=hexscope: not read::{not_read} {} of a format hexscope does not read: {kinds}",
            if not_read == 1 { "file" } else { "files" }
        );
        if o.json || o.sarif {
            eprintln!("{line}");
        } else {
            println!("{line}");
        }
    }
    let fail_list = if o.fail_on.is_empty() {
        "nothing".to_string()
    } else {
        o.fail_on.join(", ")
    };
    if let Some(file) = summary_file {
        let mut head = format!(
            "Read {read} {}; {failed} with something to fail on ({fail_list})",
            if read == 1 { "file" } else { "files" }
        );
        if not_read > 0 {
            let _ = write!(
                head,
                "; {not_read} not read, of a format hexscope does not read ({kinds})"
            );
        }
        if let Err(e) = write_summary(Path::new(&file), &head, &rows) {
            eprintln!("hexscope: the step summary could not be written: {e}");
        }
    }
    if !o.json && !o.sarif {
        let not_read = if not_read > 0 {
            format!(
                "; {not_read} not read, of a format hexscope does not read ({kinds}): --all lists them"
            )
        } else {
            String::new()
        };
        eprintln!(
            "hexscope: read {read} {}; {failed} with something to fail on ({fail_list}){not_read}",
            if read == 1 { "file" } else { "files" }
        );
    }
    Ok(if failed > 0 {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    })
}

/// Rows of the summary table, at most; past them, a count.
const SUMMARY_ROWS: usize = 500;

fn finding_label(kind: &str) -> &str {
    hexscope_core::finding_kinds::by_code(kind)
        .and_then(|wording| wording.label)
        .unwrap_or(kind)
}

fn finding_category(kind: &str) -> &str {
    hexscope_core::finding_kinds::by_code(kind)
        .and_then(|wording| wording.category)
        .unwrap_or(kind)
}

/// A file with findings as a row of the step summary: its path, format, the
/// categories of what it gives away and its problems by concern — never a value,
/// as with the annotations.
fn summary_row(path: &Path, s: &Summary, mis: Option<&Misnamed>, fails: bool) -> String {
    let cell = |t: &str| t.replace('|', "\\|").replace(['\n', '\r'], " ");
    let file = path.display().to_string();
    let file = if file.contains('`') {
        cell(&file)
    } else {
        format!("`{}`", cell(&file))
    };
    let mut gives: Vec<&str> = Vec::new();
    for (kind, _) in &s.facts {
        let category = finding_category(kind);
        if !gives.contains(&category) {
            gives.push(category);
        }
    }
    if mis.is_some() {
        gives.push("misnamed");
    }
    let problems: Vec<String> = [Concern::Damage, Concern::Hidden, Concern::Oddity]
        .into_iter()
        .filter_map(|c| {
            let n = s.count(c);
            (n > 0).then(|| format!("{n} {}", concern_name(c)))
        })
        .collect();
    let or_dash = |v: String| if v.is_empty() { "—".to_string() } else { v };
    format!(
        "| {file} | {} | {} | {} | {} |",
        s.format,
        or_dash(gives.join(", ")),
        or_dash(problems.join(", ")),
        if fails { "yes" } else { "" }
    )
}

/// Appends the run's table to the step summary GitHub shows on its page.
fn write_summary(to: &Path, head: &str, rows: &[String]) -> std::io::Result<()> {
    let mut out = format!("### hexscope\n\n{head}.\n\n");
    if rows.is_empty() {
        out.push_str("Nothing found in the files read.\n");
    } else {
        out.push_str(
            "| File | Format | Gives away | Problems | Fails |\n| --- | --- | --- | --- | --- |\n",
        );
        for row in rows.iter().take(SUMMARY_ROWS) {
            out.push_str(row);
            out.push('\n');
        }
        if rows.len() > SUMMARY_ROWS {
            let _ = writeln!(
                out,
                "\n…and {} more files with findings.",
                rows.len() - SUMMARY_ROWS
            );
        }
    }
    out.push('\n');
    std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(to)?
        .write_all(out.as_bytes())
}

/// What a misnamed file is, and the name that fits, in one line.
fn misnamed_line(m: &Misnamed) -> String {
    format!(
        "named .{}, but it is {}: apps that go by the name may refuse it; renaming it to {} fixes that",
        m.ext, m.what, m.fits
    )
}

fn human(path: &Path, s: &Summary, mis: Option<&Misnamed>) -> String {
    let mut out = format!("{}  {}\n", path.display(), s.format);
    if let Some(m) = mis {
        let _ = writeln!(out, "  misnamed {}", misnamed_line(m));
    }
    for p in &s.problems {
        let _ = writeln!(
            out,
            "  {:<8} {} (at {}, {} bytes): {}",
            concern_name(p.concern),
            p.label,
            p.offset,
            p.len,
            problem_text(p.code)
        );
    }
    for (kind, text) in &s.facts {
        let _ = writeln!(out, "  reveals  {}: {text}", finding_label(kind));
    }
    if s.format == "unknown" {
        if s.facts.is_empty() {
            out.push_str("  not read: hexscope does not read this format\n");
        } else {
            out.push_str("  format not recognized; its structure was not inspected\n");
        }
    } else if !s.complete
        && matches!(
            s.format,
            "mp3" | "flac" | "ogg" | "wav" | "rifx" | "rf64" | "bw64"
        )
    {
        out.push_str("  metadata not fully inspected; some fields may be unread\n");
    }
    if s.format != "unknown"
        && s.complete
        && s.problems.is_empty()
        && s.facts.is_empty()
        && mis.is_none()
    {
        out.push_str("  nothing found\n");
    }
    out
}

/// GitHub Actions workflow commands contain the path and finding kind, but
/// never the finding value. Values stay out of the runner's logs.
fn annotations(path: &Path, s: &Summary, mis: Option<&Misnamed>) -> Vec<String> {
    let file = escape_workflow_property(&path.display().to_string());
    let mut out = Vec::new();
    if let Some(m) = mis {
        out.push(format!(
            "::notice file={file},title=hexscope: misnamed::named .{}, but it is {}; rename it to {}",
            m.ext, m.what, m.fits
        ));
    }
    for p in &s.problems {
        let level = if p.concern == Concern::Oddity {
            "notice"
        } else {
            "error"
        };
        out.push(format!(
            "::{level} file={file},title=hexscope: {}::{}",
            concern_name(p.concern),
            escape_workflow_message(problem_text(p.code))
        ));
    }
    for (kind, _) in &s.facts {
        let label = finding_label(kind);
        let category = finding_category(kind);
        out.push(format!(
            "::warning file={file},title=hexscope: reveals {label}::{}",
            escape_workflow_message(&format!(
                "This file may reveal {category}. Inspect it locally."
            ))
        ));
    }
    out
}

fn problem_text(code: u32) -> &'static str {
    hexscope_core::docs::wording(code).unwrap_or("A problem was found in this file.")
}

/// Escape GitHub Actions command properties, including separators and line ends.
fn escape_workflow_property(value: &str) -> String {
    value
        .replace('%', "%25")
        .replace('\r', "%0D")
        .replace('\n', "%0A")
        .replace(':', "%3A")
        .replace(',', "%2C")
}

/// Escape line breaks and percent signs in GitHub Actions command messages.
fn escape_workflow_message(value: &str) -> String {
    value
        .replace('%', "%25")
        .replace('\r', "%0D")
        .replace('\n', "%0A")
}

fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn json(path: &Path, s: &Summary, mis: Option<&Misnamed>) -> String {
    let problems: Vec<String> = s
        .problems
        .iter()
        .map(|p| {
            format!(
                "{{\"code\":{},\"message\":{},\"label\":{},\"concern\":\"{}\",\"offset\":{},\"length\":{}}}",
                p.code,
                json_str(problem_text(p.code)),
                json_str(&p.label),
                concern_name(p.concern),
                p.offset,
                p.len
            )
        })
        .collect();
    let facts: Vec<String> = s
        .facts
        .iter()
        .map(|(k, t)| format!("{{\"kind\":\"{k}\",\"text\":{}}}", json_str(t)))
        .collect();
    let misnamed = mis.map_or(String::new(), |m| {
        format!(
            ",\"misnamed\":{{\"ext\":{},\"is\":{},\"fits\":{}}}",
            json_str(&m.ext),
            json_str(m.what),
            json_str(m.fits)
        )
    });
    let completeness = if s.complete && s.format != "unknown" {
        String::new()
    } else {
        ",\"complete\":false".to_string()
    };
    format!(
        "{{\"file\":{},\"format\":\"{}\",\"problems\":[{}],\"reveals\":[{}]{misnamed}{completeness}}}",
        json_str(&path.display().to_string()),
        s.format,
        problems.join(","),
        facts.join(",")
    )
}

/// A finding as a SARIF 2.1.0 result: damage an error, what is hidden or
/// given away a warning, a broken rule a note; the part's bytes as a region.
fn sarif_results(path: &Path, s: &Summary, mis: Option<&Misnamed>) -> Vec<(String, String)> {
    let uri = json_str(&path.display().to_string().replace('\\', "/"));
    let mut out = Vec::new();
    if let Some(m) = mis {
        out.push(("misnamed".to_string(), format!(
            "{{\"ruleId\":\"misnamed\",\"level\":\"note\",\"message\":{{\"text\":{}}},\"locations\":[{{\"physicalLocation\":{{\"artifactLocation\":{{\"uri\":{uri}}}}}}}]}}",
            json_str(&misnamed_line(m))
        )));
    }
    for p in &s.problems {
        let level = match p.concern {
            Concern::Damage => "error",
            Concern::Hidden => "warning",
            Concern::Oddity => "note",
        };
        let rule = format!("problem/{}", p.code);
        out.push((rule.clone(), format!(
            "{{\"ruleId\":{},\"level\":\"{level}\",\"message\":{{\"text\":{}}},\"locations\":[{{\"physicalLocation\":{{\"artifactLocation\":{{\"uri\":{uri}}},\"region\":{{\"byteOffset\":{},\"byteLength\":{}}}}}}}]}}",
            json_str(&rule),
            json_str(problem_text(p.code)),
            p.offset,
            p.len
        )));
    }
    for (kind, text) in &s.facts {
        out.push((format!("reveals/{kind}"), format!(
            "{{\"ruleId\":\"reveals/{kind}\",\"level\":\"warning\",\"message\":{{\"text\":{}}},\"locations\":[{{\"physicalLocation\":{{\"artifactLocation\":{{\"uri\":{uri}}}}}}}]}}",
            json_str(&format!("reveals {}: {text}", finding_label(kind)))
        )));
    }
    out
}

/// One SARIF log for every file read, for code scanning.
fn sarif(results: &[(String, String)]) -> String {
    // Every rule a result names, described once.
    let mut ids: Vec<&str> = results.iter().map(|(id, _)| id.as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    let rules: Vec<String> = ids
        .iter()
        .map(|id| {
            let text = match *id {
                "misnamed" => "The name says another format than the file is".to_string(),
                other if other.starts_with("problem/") => other
                    .strip_prefix("problem/")
                    .and_then(|code| code.parse().ok())
                    .and_then(hexscope_core::docs::wording)
                    .unwrap_or("A problem was found in this file.")
                    .to_string(),
                other => {
                    let kind = other.trim_start_matches("reveals/");
                    format!("The file reveals {}", finding_label(kind))
                }
            };
            format!(
                "{{\"id\":\"{id}\",\"shortDescription\":{{\"text\":{}}}}}",
                json_str(&text)
            )
        })
        .collect();
    format!(
        "{{\"version\":\"2.1.0\",\"$schema\":\"https://json.schemastore.org/sarif-2.1.0.json\",\"runs\":[{{\"tool\":{{\"driver\":{{\"name\":\"hexscope\",\"version\":\"{}\",\"informationUri\":\"https://github.com/MykytaStel/hexscope\",\"rules\":[{}]}}}},\"results\":[{}]}}]}}",
        env!("CARGO_PKG_VERSION"),
        rules.join(","),
        results
            .iter()
            .map(|(_, r)| r.as_str())
            .collect::<Vec<_>>()
            .join(",")
    )
}

/// Which copy to make.
#[derive(Clone, Copy)]
enum Make {
    Clean,
    Repair,
    Redact,
}

/// The copy's own name, when `--out` gives one: a single file, and a path
/// with an extension that is not a folder already.
fn out_file(o: &Options) -> Option<PathBuf> {
    match (&o.out, o.paths.as_slice()) {
        (Some(out), [one]) if one.is_file() && !out.is_dir() && out.extension().is_some() => {
            Some(out.clone())
        }
        _ => None,
    }
}

/// Writes a copy so that it is there whole or not at all: into a file
/// beside it first, then renamed over it in one step. With `--in-place`
/// that is the person's own file — a full disk or a Ctrl-C halfway must
/// not leave it cut short. The copy keeps the permissions of what it
/// replaces.
fn write_whole(
    to: &Path,
    write: impl FnOnce(&mut BufWriter<File>) -> std::io::Result<()>,
) -> std::io::Result<()> {
    let dir = to
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let part = tempfile::NamedTempFile::new_in(dir)?;
    let file = part.as_file().try_clone()?;
    let mut out = BufWriter::new(file);
    write(&mut out)?;
    out.flush()?;
    out.get_ref().sync_all()?;
    drop(out);
    if let Ok(meta) = std::fs::metadata(to) {
        part.as_file().set_permissions(meta.permissions())?;
    }
    part.persist(to).map(|_| ()).map_err(|e| e.error)
}

#[cfg(all(test, unix))]
mod write_whole_tests {
    use super::write_whole;
    use std::{fs, io::Write, os::unix::fs::symlink, path::PathBuf};

    #[test]
    fn does_not_follow_a_precreated_temporary_path_symlink() {
        let dir: PathBuf = std::env::temp_dir().join(format!(
            "hexscope-write-whole-symlink-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let destination = dir.join("photo-clean.jpg");
        let target = dir.join("outside-target.txt");
        let predictable_part = dir.join(format!(
            ".photo-clean.jpg.hexscope-{}.part",
            std::process::id()
        ));
        fs::write(&target, b"keep this target intact").unwrap();
        symlink(&target, &predictable_part).unwrap();

        write_whole(&destination, |out| out.write_all(b"clean copy")).unwrap();

        assert_eq!(fs::read(&target).unwrap(), b"keep this target intact");
        assert_eq!(fs::read(&destination).unwrap(), b"clean copy");
        assert!(
            fs::symlink_metadata(&predictable_part)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        fs::remove_dir_all(dir).unwrap();
    }
}

/// Where a copy goes: beside the file, into `--out`, or over it.
fn target(path: &Path, o: &Options, suffix: &str) -> PathBuf {
    if o.in_place {
        return path.to_path_buf();
    }
    if let Some(file) = out_file(o) {
        return file;
    }
    let stem = path
        .file_stem()
        .map_or_else(|| "file".into(), |s| s.to_string_lossy().into_owned());
    let name = match path.extension() {
        Some(e) => format!("{stem}-{suffix}.{}", e.to_string_lossy()),
        None => format!("{stem}-{suffix}"),
    };
    match &o.out {
        Some(dir) => dir.join(name),
        None => path.with_file_name(name),
    }
}

/// Where each of `texts` appears on a PDF's pages, as boxes to black out:
/// the page's letters in order, a space put where the gap between two says
/// there is one, matched ignoring case and how words are spaced — as the
/// page's own search does.
fn places(data: &[u8], texts: &[String]) -> Vec<(u32, [f64; 4])> {
    const PAD: f64 = 0.6;
    let mut out = Vec::new();
    for page in hexscope_core::pdf::page_texts(data) {
        // Each character, lower case, and the glyph it came from.
        let mut chars: Vec<(char, Option<usize>)> = Vec::new();
        let g = &page.glyphs;
        for (i, (area, text)) in g.iter().enumerate() {
            if let Some((prev, _)) = i.checked_sub(1).and_then(|p| g.get(p)) {
                let h = (area[3] - area[1]).max(prev[3] - prev[1]).max(0.01);
                let same_line = (area[1] - prev[1]).abs() < 0.3 * h;
                let gap = area[0] - prev[2];
                let spaced = chars.last().is_some_and(|c| c.0.is_whitespace())
                    || text.starts_with(char::is_whitespace);
                if (!same_line || gap > 0.2 * h) && !spaced && !text.is_empty() {
                    chars.push((' ', None));
                }
            }
            for c in text.chars() {
                let lower = c.to_lowercase().next().unwrap_or(c);
                chars.push((if lower.is_whitespace() { ' ' } else { lower }, Some(i)));
            }
        }
        for query in texts {
            let words: Vec<Vec<char>> = query
                .split_whitespace()
                .map(|w| {
                    w.chars()
                        .map(|c| c.to_lowercase().next().unwrap_or(c))
                        .collect()
                })
                .collect();
            let Some(first) = words.first() else { continue };
            let mut at = 0;
            while at < chars.len() {
                let word_at = |k: usize, w: &[char]| {
                    w.iter()
                        .enumerate()
                        .all(|(j, c)| chars.get(k + j).is_some_and(|x| x.0 == *c))
                };
                if !word_at(at, first) {
                    at += 1;
                    continue;
                }
                let mut end = at + first.len();
                let mut ok = true;
                for w in words.iter().skip(1) {
                    let mut k = end;
                    while chars.get(k).is_some_and(|c| c.0 == ' ') {
                        k += 1;
                    }
                    if k == end || !word_at(k, w) {
                        ok = false;
                        break;
                    }
                    end = k + w.len();
                }
                if !ok {
                    at += 1;
                    continue;
                }
                // The glyphs matched, a box per line they run along.
                let mut boxes: Vec<[f64; 4]> = Vec::new();
                let mut last = None;
                for (_, glyph) in chars.get(at..end).unwrap_or(&[]) {
                    let Some(i) = glyph.filter(|i| Some(*i) != last) else {
                        continue;
                    };
                    last = Some(i);
                    let Some(([l, b, r, t], _)) = g.get(i) else {
                        continue;
                    };
                    let h = t - b;
                    match boxes.last_mut() {
                        Some(bx)
                            if (bx[1] - b).abs() < 0.3 * h.max(0.01) + PAD
                                && l - bx[2] < 1.5 * h =>
                        {
                            *bx = [
                                bx[0].min(l - PAD),
                                bx[1].min(b - PAD),
                                bx[2].max(r + PAD),
                                bx[3].max(t + PAD),
                            ];
                        }
                        _ => boxes.push([l - PAD, b - PAD, r + PAD, t + PAD]),
                    }
                }
                out.extend(boxes.into_iter().map(|b| (page.page, b)));
                at = end;
            }
        }
    }
    out
}

#[derive(Clone, Copy)]
enum Done {
    Made,
    Failed,
    Nothing,
}

/// Parses the written destination, using the large-movie path when possible.
fn verify_written(
    source: &VerificationSnapshot,
    path: &Path,
) -> Result<(String, VerificationReport), String> {
    let failed_to_read = |e: std::io::Error| format!("{}: {e}", path.display());
    let output = match movie::read(path).map_err(failed_to_read)? {
        Some(m) => summary_of(&Document::Video(parse_video_gapped(&m.given, &m.gaps))),
        None => summarize(&input::read(path).map_err(failed_to_read)?),
    };
    let format = output.format.to_string();
    let report = verification::compare(source, &verification::snapshot(&output));
    Ok((format, report))
}

fn verification_json(source: &Path, output: Option<&Path>, report: &VerificationReport) -> String {
    let report = report.to_json();
    let fields = report.get(1..report.len() - 1).unwrap_or_default();
    match output {
        Some(output) => format!(
            "{{\"source\":{},\"output\":{},\"operation_state\":\"written\",{fields}}}",
            json_str(&source.display().to_string()),
            json_str(&output.display().to_string())
        ),
        None => format!(
            "{{\"source\":{},\"output\":null,\"operation_state\":\"not_created\",{fields}}}",
            json_str(&source.display().to_string())
        ),
    }
}

fn show_verification(
    source: &Path,
    output: Option<&Path>,
    format: &str,
    report: &VerificationReport,
    json: bool,
) {
    if json {
        println!("{}", verification_json(source, output, report));
        return;
    }
    match output {
        Some(output) => println!("{} → {}", source.display(), output.display()),
        None => println!("{}: no output was available to verify", source.display()),
    }
    for (status, findings) in [
        ("Removed", report.removed.as_slice()),
        ("Still present", report.present.as_slice()),
        ("Not checked", report.unchecked.as_slice()),
    ] {
        println!("  {status}:");
        if findings.is_empty() {
            println!("    (none)");
            continue;
        }
        for finding in findings {
            let label = verification_label(&finding.kind);
            match verification_reason_text(finding.reason, format) {
                Some(reason) => println!("    {label} — {reason}"),
                None => println!("    {label}"),
            }
        }
    }
}

fn verification_label(kind: &str) -> String {
    if let Some(label) = hexscope_core::finding_kinds::by_code(kind).and_then(|words| words.label) {
        return label.to_string();
    }
    kind.split('_')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            chars
                .next()
                .map(|first| first.to_uppercase().collect::<String>() + chars.as_str())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn verification_reason_text(reason: VerificationReason, format: &str) -> Option<String> {
    let message = hexscope_core::verification::reason_words(reason.code())?.message;
    (!message.is_empty()).then(|| message.replace("{format}", &format.to_uppercase()))
}

/// Writes a copy that was made, or says why none was.
fn finish(
    path: &Path,
    o: &Options,
    kind: Make,
    result: Result<(Vec<u8>, Vec<String>), &str>,
    write: impl FnOnce(&[u8], &mut BufWriter<File>) -> std::io::Result<()>,
) -> Result<Done, String> {
    match result {
        Ok((bytes, what)) => {
            let to = target(
                path,
                o,
                match kind {
                    Make::Clean => "clean",
                    Make::Repair => "repaired",
                    Make::Redact => "redacted",
                },
            );
            if !o.in_place && to.exists() {
                let output = std::fs::canonicalize(&to).map_err(|e| e.to_string())?;
                if files(&o.paths)?
                    .iter()
                    .any(|p| std::fs::canonicalize(p).ok().as_ref() == Some(&output))
                {
                    return Err(
                        "output would overwrite an input file; use a different output path".into(),
                    );
                }
            }
            write_whole(&to, |out| write(&bytes, out))
                .map_err(|e| format!("{}: {e}", to.display()))?;
            if !o.verify {
                println!("{} → {}", path.display(), to.display());
                for w in what {
                    println!("  {w}");
                }
            }
            Ok(Done::Made)
        }
        // A file with nothing to do is not a failure; one that could not be
        // done is said, and counted.
        Err(reason)
            if reason.starts_with("there is nothing")
                || reason.starts_with("nothing in it")
                || reason.starts_with("hexscope cleans")
                || reason.starts_with("hexscope repairs")
                || reason.starts_with("hexscope redacts") =>
        {
            Ok(Done::Nothing)
        }
        Err(reason) => {
            eprintln!("hexscope: {}: not done, as {reason}", path.display());
            Ok(Done::Failed)
        }
    }
}

fn copies(args: &[String], kind: Make) -> Result<ExitCode, String> {
    let o = options(args)?;
    if o.verify && !matches!(kind, Make::Clean) {
        return Err("--verify is available only with clean".into());
    }
    if o.receipt.is_some() {
        if !matches!(kind, Make::Clean) {
            return Err("--receipt is available only with clean".into());
        }
        if !o.verify {
            return Err("--receipt requires --verify".into());
        }
    }
    let receipt_inputs = if o.receipt.is_some() {
        let inputs = files(&o.paths)?;
        if inputs.len() != 1 {
            return Err("--receipt accepts exactly one input file".into());
        }
        let input = &inputs[0];
        let output = target(input, &o, "clean");
        if !o.in_place && std::fs::symlink_metadata(&output).is_ok() {
            return Err("clean-copy output already exists".into());
        }
        let receipt = o
            .receipt
            .as_deref()
            .ok_or_else(|| "--receipt requires a receipt path".to_string())?;
        if normalized_path(receipt)? == normalized_path(input)?
            || normalized_path(receipt)? == normalized_path(&output)?
        {
            return Err("--receipt cannot overwrite an input or clean copy".into());
        }
        if std::fs::symlink_metadata(receipt).is_ok() {
            return Err("receipt destination already exists".into());
        }
        Some(inputs)
    } else {
        None
    };
    match (&o.out, out_file(&o)) {
        (Some(dir), None) => {
            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        (_, Some(file)) => {
            if let Some(parent) = file.parent().filter(|p| !p.as_os_str().is_empty()) {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("{}: {e}", parent.display()))?;
            }
        }
        _ => {}
    }
    if matches!(kind, Make::Redact) && o.texts.is_empty() {
        return Err("redact needs what to black out: --text \"a name\"".into());
    }
    if o.in_place && matches!(kind, Make::Repair) {
        return Err("repair keeps the damaged file: use --out, or the default beside it".into());
    }
    let (mut made, mut failed) = (0, 0);
    let mut verification_failed = false;
    let inputs = match receipt_inputs {
        Some(inputs) => inputs,
        None => files(&o.paths)?,
    };
    let mut destinations = std::collections::BTreeSet::new();
    for path in &inputs {
        let output = target(
            path,
            &o,
            match kind {
                Make::Clean => "clean",
                Make::Repair => "repaired",
                Make::Redact => "redacted",
            },
        );
        let output_key = if output.exists() {
            std::fs::canonicalize(&output).map_err(|e| e.to_string())?
        } else {
            std::fs::canonicalize(
                output
                    .parent()
                    .filter(|p| !p.as_os_str().is_empty())
                    .unwrap_or(Path::new(".")),
            )
            .map_err(|e| e.to_string())?
            .join(output.file_name().ok_or("invalid output name")?)
        };
        if !destinations.insert(output_key.clone()) {
            return Err("multiple inputs have the same output name; use batch --out DIR".into());
        }
    }
    for path in inputs {
        if matches!(kind, Make::Clean)
            && let Some(m) = movie::read(&path).map_err(|e| format!("{}: {e}", path.display()))?
        {
            let source_snapshot = o.verify.then(|| {
                verification::snapshot(&summary_of(&Document::Video(parse_video_gapped(
                    &m.given, &m.gaps,
                ))))
            });
            let output_path = target(&path, &o, "clean");
            let result = clean_video_gapped(&m.given, &m.gaps)
                .map(|c| (c.bytes, c.removed.into_iter().map(|r| r.what).collect()))
                .map_err(|e| e.reason());
            let write = |copy: &[u8], out: &mut BufWriter<File>| m.write_copy(copy, &path, out);
            let done = finish(&path, &o, kind, result, write)?;
            match done {
                Done::Made => made += 1,
                Done::Failed => failed += 1,
                Done::Nothing => {}
            }
            if o.verify {
                let source = source_snapshot
                    .as_ref()
                    .expect("snapshot requested with --verify");
                if matches!(done, Done::Made) {
                    let copy_snapshot = o
                        .receipt
                        .as_ref()
                        .map(|_| receipt::snapshot_copy(&output_path))
                        .transpose()?;
                    let verify_path = copy_snapshot
                        .as_ref()
                        .map_or(output_path.as_path(), receipt::CopySnapshot::path);
                    let (format, report) = verify_written(source, verify_path)?;
                    show_verification(&path, Some(&output_path), &format, &report, o.json);
                    if let Some(receipt_path) = &o.receipt {
                        let copy_snapshot = copy_snapshot
                            .as_ref()
                            .ok_or_else(|| "could not create verification snapshot".to_string())?;
                        receipt::write_copy_receipt(
                            receipt_path,
                            copy_snapshot.sha256(),
                            &format,
                            &report,
                        )?;
                    }
                    verification_failed |=
                        !report.present.is_empty() || !report.unchecked.is_empty();
                } else {
                    let report = VerificationReport::skipped();
                    show_verification(&path, None, &source.format, &report, o.json);
                    verification_failed = true;
                }
            }
            continue;
        }
        let data = input::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let source_snapshot = o.verify.then(|| verification::snapshot(&summarize(&data)));
        let result = match kind {
            Make::Clean => clean_with(
                &data,
                CleanOptions {
                    comments_and_notes: o.notes,
                },
            )
            .map(|c| {
                (
                    c.bytes,
                    c.removed.into_iter().map(|r| r.what).collect::<Vec<_>>(),
                )
            })
            .map_err(|e| e.reason()),
            Make::Repair => repair(&data)
                .map(|r| (r.bytes, r.fixed))
                .map_err(|e| e.reason()),
            Make::Redact => {
                let places = places(&data, &o.texts);
                if !hexscope_core::pdf::is_pdf(&data) {
                    Err("hexscope redacts PDFs")
                } else if places.is_empty() {
                    Err("none of it is on the pages as text")
                } else {
                    hexscope_core::clean::redact(&data, &places, &[])
                        .map(|c| {
                            let mut what = vec![format!(
                                "{} {} blacked out",
                                places.len(),
                                if places.len() == 1 { "place" } else { "places" }
                            )];
                            what.extend(c.removed.into_iter().map(|r| r.what));
                            (c.bytes, what)
                        })
                        .map_err(|e| e.reason())
                }
            }
        };
        let write = |copy: &[u8], out: &mut BufWriter<File>| out.write_all(copy);
        let output_path = target(&path, &o, "clean");
        let done = finish(&path, &o, kind, result, write)?;
        match done {
            Done::Made => made += 1,
            Done::Failed => failed += 1,
            Done::Nothing => {}
        }
        if o.verify {
            drop(data);
            let source = source_snapshot
                .as_ref()
                .expect("snapshot requested with --verify");
            if matches!(done, Done::Made) {
                let copy_snapshot = o
                    .receipt
                    .as_ref()
                    .map(|_| receipt::snapshot_copy(&output_path))
                    .transpose()?;
                let verify_path = copy_snapshot
                    .as_ref()
                    .map_or(output_path.as_path(), receipt::CopySnapshot::path);
                let (format, report) = verify_written(source, verify_path)?;
                show_verification(&path, Some(&output_path), &format, &report, o.json);
                if let Some(receipt_path) = &o.receipt {
                    let copy_snapshot = copy_snapshot
                        .as_ref()
                        .ok_or_else(|| "could not create verification snapshot".to_string())?;
                    receipt::write_copy_receipt(
                        receipt_path,
                        copy_snapshot.sha256(),
                        &format,
                        &report,
                    )?;
                }
                verification_failed |= !report.present.is_empty() || !report.unchecked.is_empty();
            } else {
                let report = VerificationReport::skipped();
                show_verification(&path, None, &source.format, &report, o.json);
                verification_failed = true;
            }
        }
    }
    eprintln!(
        "hexscope: {made} {} made",
        if made == 1 { "copy" } else { "copies" }
    );
    Ok(
        if verification_failed || failed > 0 || (o.verify && made == 0) {
            ExitCode::from(1)
        } else {
            ExitCode::SUCCESS
        },
    )
}

/// Resolve a path for collision checks even when its leaf or some parents do
/// not exist yet. Existing ancestors are canonicalized so symlink aliases do
/// not let the receipt replace an input or clean copy through another name.
fn normalized_path(path: &Path) -> Result<PathBuf, String> {
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|e| e.to_string())?
            .join(path)
    };
    let mut cursor = absolute.as_path();
    let mut missing = Vec::new();
    while !cursor.exists() {
        let name = cursor
            .file_name()
            .ok_or_else(|| "invalid destination path".to_string())?;
        missing.push(name.to_os_string());
        cursor = cursor
            .parent()
            .ok_or_else(|| "invalid destination path".to_string())?;
    }
    let mut normalized = std::fs::canonicalize(cursor).map_err(|e| e.to_string())?;
    for component in missing.into_iter().rev() {
        normalized.push(component);
    }
    Ok(normalized)
}

#[cfg(test)]
mod verification_display_tests {
    use super::{VerificationReason, verification_reason_text};

    #[test]
    fn every_shared_reason_has_human_copy_without_machine_codes() {
        let cases = [
            (VerificationReason::Removed, None),
            (
                VerificationReason::StillPresent,
                Some("This finding is still present in the copy."),
            ),
            (
                VerificationReason::ValueChangedSameKind,
                Some("A different value remains in the copy."),
            ),
            (
                VerificationReason::NoStableValue,
                Some("This finding has no stable value to compare."),
            ),
            (
                VerificationReason::CoverageIncomplete,
                Some("hexscope cannot yet confirm whether this JPEG finding was removed."),
            ),
            (
                VerificationReason::ParseIncomplete,
                Some(
                    "hexscope could not completely read the copy, so its findings were not checked.",
                ),
            ),
            (
                VerificationReason::UnexpectedOutput,
                Some("This finding appeared in the copy but was not found in the source file."),
            ),
            (
                VerificationReason::NoComparableFindings,
                Some("No comparable findings were available to check."),
            ),
            (
                VerificationReason::VerificationSkipped,
                Some("Check unavailable."),
            ),
        ];

        for (reason, expected) in cases {
            let actual = verification_reason_text(reason, "jpeg");
            assert_eq!(actual.as_deref(), expected, "{}", reason.code());
            if let Some(text) = actual {
                assert!(!text.contains(reason.code()), "{text}");
            }
        }

        assert_eq!(
            verification_reason_text(VerificationReason::CoverageIncomplete, "pdf").as_deref(),
            Some("hexscope cannot yet confirm whether this PDF finding was removed.")
        );
    }
}
