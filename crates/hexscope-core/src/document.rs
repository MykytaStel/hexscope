//! Recognising a file's format and parsing it with the right module.

#[cfg(feature = "audio")]
use crate::audio::{self, AudioDocument, AudioFormat};
use crate::cfb::{self, CfbDocument, parse_cfb};
use crate::docs::{Concern, Doc, Table};
use crate::eml::{self, EmlDocument, parse_eml};
use crate::gif::{self, GifDocument, parse_gif};
use crate::heif::{self, HeifDocument, parse_heif};
use crate::jpeg::{self, JpegDocument, parse_jpeg};
use crate::model::{ByteRange, NodeKind, ParseTree};
use crate::pdf::{self, PdfDocument, parse_pdf};
use crate::png::{PngDocument, parse_png};
use crate::resource::{BudgetError, ResourceBudget};
use crate::rtf::{self, RtfDocument, parse_rtf};
use crate::summary::{Summary, summary_of};
use crate::svg::{self, SvgDocument, parse_svg};
use crate::tiff::{self, TiffDocument, parse_tiff_file};
use crate::video::{self, VideoDocument, parse_video};
use crate::wasm::{self, WasmDocument, parse_wasm};
use crate::webp::{self, WebpDocument, parse_webp};
use crate::zip::{self, ZipDocument, parse_zip};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Png,
    Jpeg,
    Heif,
    Webp,
    Gif,
    Tiff,
    Video,
    Pdf,
    Zip,
    Wasm,
    Eml,
    Cfb,
    Rtf,
    Svg,
    Mp3,
    Flac,
    Ogg,
    Wav,
    Unknown,
}

/// A parsed file of any supported format. Every variant carries a tree;
/// what else it carries depends on what the format has to show.
#[derive(Debug)]
pub enum Document {
    Png(PngDocument),
    Jpeg(JpegDocument),
    Heif(HeifDocument),
    Webp(WebpDocument),
    Gif(GifDocument),
    Tiff(TiffDocument),
    Video(VideoDocument),
    Pdf(PdfDocument),
    Zip(ZipDocument),
    Wasm(WasmDocument),
    Eml(EmlDocument),
    Cfb(CfbDocument),
    Rtf(RtfDocument),
    Svg(SvgDocument),
    #[cfg(feature = "audio")]
    Audio(AudioDocument),
    Unknown(UnknownDocument),
}

/// A file in no format hexscope reads: what it looks like, and what its
/// text says about who made it (strings.rs).
#[derive(Debug)]
pub struct UnknownDocument {
    pub tree: ParseTree,
    pub facts: Vec<crate::facts::DocumentFact>,
}

impl Document {
    pub fn tree(&self) -> &ParseTree {
        match self {
            Document::Png(d) => &d.tree,
            Document::Jpeg(d) => &d.tree,
            Document::Heif(d) => &d.tree,
            Document::Webp(d) => &d.tree,
            Document::Gif(d) => &d.tree,
            Document::Tiff(d) => &d.tree,
            Document::Video(d) => &d.tree,
            Document::Pdf(d) => &d.tree,
            Document::Zip(d) => &d.tree,
            Document::Wasm(d) => &d.tree,
            Document::Eml(d) => &d.tree,
            Document::Cfb(d) => &d.tree,
            Document::Rtf(d) => &d.tree,
            Document::Svg(d) => &d.tree,
            #[cfg(feature = "audio")]
            Document::Audio(d) => &d.tree,
            Document::Unknown(d) => &d.tree,
        }
    }

    pub fn format(&self) -> Format {
        match self {
            Document::Png(_) => Format::Png,
            Document::Jpeg(_) => Format::Jpeg,
            Document::Heif(_) => Format::Heif,
            Document::Webp(_) => Format::Webp,
            Document::Gif(_) => Format::Gif,
            Document::Tiff(_) => Format::Tiff,
            Document::Video(_) => Format::Video,
            Document::Pdf(_) => Format::Pdf,
            Document::Zip(_) => Format::Zip,
            Document::Wasm(_) => Format::Wasm,
            Document::Eml(_) => Format::Eml,
            Document::Cfb(_) => Format::Cfb,
            Document::Rtf(_) => Format::Rtf,
            Document::Svg(_) => Format::Svg,
            #[cfg(feature = "audio")]
            Document::Audio(d) => match d.format {
                AudioFormat::Mp3 => Format::Mp3,
                AudioFormat::Flac => Format::Flac,
                AudioFormat::Ogg | AudioFormat::OggVorbis | AudioFormat::OggOpus => Format::Ogg,
                AudioFormat::Wav | AudioFormat::Rifx | AudioFormat::Rf64 | AudioFormat::Bw64 => {
                    Format::Wav
                }
            },
            Document::Unknown(_) => Format::Unknown,
        }
    }
}

/// Parses any file. Never fails: an unrecognised format still yields a tree
/// that says so, and names the format when its signature is familiar.
pub fn parse(data: &[u8]) -> Document {
    parse_with(data, |bytes| Document::Zip(parse_zip(bytes)))
}

/// The shared dispatch: `zip_document` builds the archive when the file is
/// one, so the budgeted entry can meter that format without keeping a second
/// copy of the signature order.
fn parse_with(data: &[u8], zip_document: impl FnOnce(&[u8]) -> Document) -> Document {
    // "PNG" in bytes 1-3 is enough: a signature damaged elsewhere — by a
    // text-mode transfer, say — is a broken PNG, not an unknown file.
    if data.get(1..4) == Some(b"PNG") {
        return Document::Png(parse_png(data));
    }
    if data.starts_with(&jpeg::MAGIC) {
        return Document::Jpeg(parse_jpeg(data));
    }
    if heif::is_heif(data) {
        return Document::Heif(parse_heif(data));
    }
    if webp::is_webp(data) {
        return Document::Webp(parse_webp(data));
    }
    if gif::is_gif(data) {
        return Document::Gif(parse_gif(data));
    }
    if tiff::is_tiff(data) {
        return Document::Tiff(parse_tiff_file(data));
    }
    #[cfg(feature = "audio")]
    if let Some(doc) = audio::parse(data) {
        return Document::Audio(doc);
    }
    if video::is_video(data) {
        return Document::Video(parse_video(data));
    }
    // A family left out of the build is never reached, and not linked.
    if cfg!(feature = "module") && wasm::is_wasm(data) {
        return Document::Wasm(parse_wasm(data));
    }
    if cfg!(feature = "pdf") && pdf::is_pdf(data) {
        return Document::Pdf(parse_pdf(data));
    }
    if cfg!(feature = "office") && cfb::is_cfb(data) {
        return Document::Cfb(parse_cfb(data));
    }
    // After the images, whose files may carry a ZIP on their end: an
    // archive is what the file is only when nothing earlier claimed it.
    if cfg!(feature = "office") && zip::is_zip(data) {
        return zip_document(data);
    }
    // A document in Rich Text Format: text, but opened by its own signature.
    if cfg!(feature = "office") && rtf::is_rtf(data) {
        return Document::Rtf(parse_rtf(data));
    }
    // A drawing in XML, known by its first element.
    if cfg!(feature = "svg") && svg::is_svg(data) {
        return Document::Svg(parse_svg(data));
    }
    if cfg!(feature = "svg")
        && data.starts_with(b"\x1F\x8B")
        && let Some(doc) = svg::parse_svgz(data)
    {
        return Document::Svg(doc);
    }
    // Text last: a message is header lines, and nothing binary claims it.
    if cfg!(feature = "mail") && eml::is_eml(data) {
        return Document::Eml(parse_eml(data));
    }
    Document::Unknown(unknown(data))
}

/// A parsed file and the first resource stop, if any. Only measured stages
/// can set the limitation; a format that is not metered yet keeps its
/// ordinary summary.
#[derive(Debug)]
pub struct BudgetedDocument {
    document: Document,
    limitation: Option<BudgetError>,
}

impl BudgetedDocument {
    pub fn document(&self) -> &Document {
        &self.document
    }

    /// The first typed resource stop, or `None` when the measured work fit.
    pub fn limitation(&self) -> Option<BudgetError> {
        self.limitation
    }

    /// The ordinary summary, forced incomplete by a resource stop. A limit
    /// is a tool limitation, not evidence of damage.
    pub fn summary(&self) -> Summary {
        let mut summary = summary_of(&self.document);
        if self.limitation.is_some() {
            summary.complete = false;
        }
        summary
    }

    /// Split into the parsed document and the typed stop, for a caller that
    /// carries its own summary or wire fields.
    pub fn into_parts(self) -> (Document, Option<BudgetError>) {
        (self.document, self.limitation)
    }
}

/// Parses with one operation budget. The root checkpoint is admitted once;
/// today ZIP metadata reads are the only metered stage, so other formats
/// return the same document as [`parse`] with no limitation. A metered stop
/// retains the evidence already read instead of being downgraded to damage.
pub fn parse_budgeted(
    data: &[u8],
    budget: &mut ResourceBudget,
) -> Result<BudgetedDocument, BudgetError> {
    budget.check_depth(0)?;
    let mut limitation = None;
    let document = parse_with(data, |bytes| {
        let inspection = zip::inspect_zip_admitted(bytes, budget);
        let (zip, stop) = inspection.into_parts();
        limitation = stop;
        Document::Zip(zip)
    });
    Ok(BudgetedDocument {
        document,
        limitation,
    })
}

/// Signatures of formats people are likely to drop in, so the answer can be
/// "that is a gzip" rather than "unrecognised".
pub(crate) fn identify(data: &[u8]) -> Option<(&'static str, u64)> {
    const SIGNATURES: [(&[u8], &str); 10] = [
        (b"\x7FELF", "an ELF executable"),
        (b"\xCF\xFA\xED\xFE", "a Mach-O executable"),
        (b"MZ", "a Windows executable"),
        (b"\x1F\x8B", "a gzip archive"),
        (b"7z\xBC\xAF\x27\x1C", "a 7-Zip archive"),
        (b"Rar!", "a RAR archive"),
        (b"OggS", "an Ogg media file"),
        (b"RF64", "an RF64 WAVE file"),
        (b"BW64", "a BW64 WAVE file"),
        (b"RIFX", "a big-endian RIFX/WAVE file"),
    ];
    if let Some((sig, name)) = SIGNATURES.iter().find(|(sig, _)| data.starts_with(sig)) {
        return Some((name, sig.len() as u64));
    }
    None
}

/// Whether the start of a file reads as text: UTF-8, with no control
/// characters but tabs and line ends. A cut in the middle of a character
/// at the end of the sample does not count against it.
fn is_text(data: &[u8]) -> bool {
    let sample = &data[..data.len().min(4096)];
    let valid = match std::str::from_utf8(sample) {
        Ok(s) => s,
        Err(e) if e.valid_up_to() + 4 > sample.len() && e.error_len().is_none() => {
            std::str::from_utf8(&sample[..e.valid_up_to()]).unwrap_or_default()
        }
        Err(_) => return false,
    };
    !valid.is_empty()
        && valid
            .chars()
            .all(|c| !c.is_control() || matches!(c, '\t' | '\n' | '\r'))
}

fn unknown(data: &[u8]) -> UnknownDocument {
    let mut tree = ParseTree::new();
    let root = tree.add(
        None,
        "File",
        ByteRange::new(0, data.len() as u64),
        NodeKind::Container,
        None,
    );
    let text = is_text(data);
    let (label, len) = match (data.is_empty(), identify(data)) {
        (true, _) => ("empty file".to_string(), 0),
        (false, Some((name, len))) => (format!("this looks like {name} — not supported yet"), len),
        (false, None) if text => (
            "plain text, which reads in the column beside the bytes".to_string(),
            data.len() as u64,
        ),
        (false, None) => (
            "format not recognised by its first bytes".to_string(),
            data.len().min(8) as u64,
        ),
    };
    // Only an empty file is something wrong with it; the rest say what the
    // file is, or that hexscope cannot tell.
    let kind = if data.is_empty() {
        NodeKind::Error
    } else {
        NodeKind::Field
    };
    tree.add(Some(root), label, ByteRange::new(0, len), kind, None);
    // Plain text says itself in the column beside the bytes; anything else
    // is looked through for the names its text holds.
    let mut facts = Vec::new();
    if cfg!(feature = "strings") && !text {
        for f in crate::strings::scan(data) {
            let label = if f.kind == "account" {
                "a path on someone's computer"
            } else {
                "an email address"
            };
            let node = tree.add(
                Some(root),
                label,
                ByteRange::new(f.at, f.len),
                NodeKind::Field,
                None,
            );
            facts.push(crate::facts::DocumentFact {
                kind: f.kind,
                text: f.text,
                node,
            });
        }
    }
    UnknownDocument { tree, facts }
}

/// What the parts of a file hexscope does not read are.
const DOCS: Table = &[
    (
        "File",
        Doc::new("A file in a format hexscope does not take apart; its bytes are still shown."),
    ),
    (
        "empty file",
        Doc::new("The file has no bytes at all.").concern(Concern::Damage),
    ),
    (
        "this looks like *",
        Doc::new("The file starts the way this other format does, one hexscope does not read yet."),
    ),
    (
        "plain text*",
        Doc::new(
            "Text, not a format hexscope takes apart: every byte is shown, and the words read in the text column beside them.",
        ),
    ),
    (
        "a path on someone's computer",
        Doc::new(
            "A folder in someone's home, kept in the file's own data: its name is the account of whoever made the file, or the computer it was built on.",
        ),
    ),
    (
        "an email address",
        Doc::new(
            "An email address in the file's own data: whoever wrote it, or whoever the program that made it belonged to.",
        ),
    ),
    (
        "format not recognised*",
        Doc::new(
            "The first bytes match no format hexscope knows, so what the file is cannot be told from them.",
        ),
    ),
];

/// Every explanation here, for the page's copy of the sentences ([`crate::docs::every`]).
pub(crate) const EVERY: &[Table] = &[DOCS];

/// The explanation of a part of a file hexscope does not read.
pub(crate) fn docs(label: &str) -> Option<Doc> {
    // Unknown files are described whatever the node's kind: their only
    // nodes are the root and the message saying what the file is not.
    DOCS.iter()
        .find(|(p, _)| crate::docs::glob(p, label))
        .map(|(_, d)| *d)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(feature = "office")]
    use crate::resource::ResourceKind;
    use crate::resource::{ResourceAmounts, ResourceLimits};

    #[test]
    fn metadata_facts_are_available_without_office_formats() {
        let fact = crate::facts::DocumentFact {
            kind: "audio-tag",
            text: "artist: Sample Artist".into(),
            node: 0,
        };
        assert_eq!(fact.kind, "audio-tag");
        assert_eq!(fact.text, "artist: Sample Artist");
    }

    #[test]
    fn dispatches_by_signature() {
        let png = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
        assert_eq!(parse(&png).format(), Format::Png);
        assert_eq!(parse(&[0xFF, 0xD8, 0xFF, 0xE0]).format(), Format::Jpeg);
        assert_eq!(parse(b"hello").format(), Format::Unknown);
        #[cfg(feature = "office")]
        assert_eq!(parse(b"PK\x03\x04 and the rest").format(), Format::Zip);
        #[cfg(feature = "office")]
        assert_eq!(parse(b"PK\x05\x06").format(), Format::Zip);
        #[cfg(feature = "pdf")]
        assert_eq!(parse(b"%PDF-1.7 ...").format(), Format::Pdf);
        assert_eq!(parse(b"\0\0\0\x10ftypheic\0\0\0\0").format(), Format::Heif);
        assert_eq!(parse(b"\0\0\0\x10ftypisom\0\0\0\0").format(), Format::Video);
        #[cfg(feature = "module")]
        assert_eq!(parse(b"\0asm\x01\0\0\0").format(), Format::Wasm);
    }

    #[cfg(feature = "audio")]
    #[test]
    fn dispatches_mpeg_audio_by_frame_header() {
        let doc = parse(&[0xff, 0xfb, 0x90, 0x64]);
        assert_eq!(doc.format(), Format::Mp3);
        assert_eq!(crate::summary::summary_of(&doc).format, "mp3");
    }

    #[test]
    fn a_png_with_a_damaged_signature_is_still_a_png() {
        // What an 8-bit-stripping transfer does to the first byte.
        let damaged = [0x09, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
        assert_eq!(parse(&damaged).format(), Format::Png);
    }

    #[test]
    fn familiar_formats_are_named() {
        let label = |data: &[u8]| {
            let doc = parse(data);
            let tree = doc.tree();
            tree.get(tree.get(0).children[0]).label.clone()
        };
        assert!(label(b"\x1F\x8B\x08....").contains("gzip"));
        assert!(label(b"").contains("empty"));
        assert!(label(b"just some text\n").starts_with("plain text"));
        assert!(label("пам'ять, cut mid-char: \u{00e9}".as_bytes()).starts_with("plain text"));
        assert!(label(b"\x00\x01binary").contains("not recognised"));
    }

    #[test]
    fn only_an_empty_file_is_a_problem_among_unknown_ones() {
        let kind = |data: &[u8]| {
            let doc = parse(data);
            let tree = doc.tree();
            tree.get(tree.get(0).children[0]).kind
        };
        assert_eq!(kind(b""), NodeKind::Error);
        for data in [&b"text\n"[..], b"\x1F\x8B\x08....", b"\x00\x01binary"] {
            assert_eq!(kind(data), NodeKind::Field);
        }
    }

    #[test]
    fn every_input_returns_a_tree() {
        for data in [
            &b""[..],
            b"\xFF",
            b"\xFF\xD8",
            b"\xFF\xD8\xFF",
            b"xPNG",
            b"RIFF",
        ] {
            assert!(!parse(data).tree().is_empty());
        }
    }

    #[cfg(feature = "office")]
    fn generous_budget() -> ResourceBudget {
        ResourceBudget::new(ResourceLimits {
            totals: ResourceAmounts {
                read_bytes: u64::MAX,
                allocation_bytes: u64::MAX,
                nodes: u64::MAX,
                expanded_bytes: u64::MAX,
                work_units: u64::MAX,
            },
            max_depth: 1,
        })
    }

    #[cfg(feature = "office")]
    fn all_properties_docx() -> Vec<u8> {
        std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/all-office-properties.docx"
        ))
        .expect("office fixture")
    }

    #[cfg(feature = "office")]
    #[test]
    fn a_resource_stop_marks_a_metered_document_partial_without_damage() {
        use crate::coverage::CoverageStatus;
        use crate::docs::Concern;
        let bytes = all_properties_docx();
        let mut limits = generous_budget().limits();
        limits.totals.expanded_bytes = 0;
        let mut budget = ResourceBudget::new(limits);
        let inspected = parse_budgeted(&bytes, &mut budget).expect("root admitted");
        assert!(matches!(
            inspected.limitation(),
            Some(BudgetError::Exhausted {
                kind: ResourceKind::ExpandedBytes,
                ..
            })
        ));
        assert_eq!(inspected.document().format(), Format::Zip);
        let summary = inspected.summary();
        assert_eq!(summary.inspection_status(), CoverageStatus::Partial);
        assert_eq!(summary.count(Concern::Damage), 0);
    }

    #[cfg(feature = "office")]
    #[test]
    fn an_unspent_budget_keeps_the_legacy_summary() {
        let bytes = all_properties_docx();
        let mut budget = generous_budget();
        let inspected = parse_budgeted(&bytes, &mut budget).expect("root admitted");
        assert_eq!(inspected.limitation(), None);
        assert_eq!(inspected.summary(), summary_of(&parse(&bytes)));
        assert!(budget.used().expanded_bytes > 0);
    }

    #[test]
    fn an_unmetered_format_keeps_its_summary_under_a_spent_budget() {
        let png = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
        let mut budget = ResourceBudget::new(ResourceLimits {
            totals: ResourceAmounts::default(),
            max_depth: 1,
        });
        let inspected = parse_budgeted(&png, &mut budget).expect("root admitted");
        assert_eq!(inspected.limitation(), None);
        assert_eq!(inspected.summary(), summary_of(&parse(&png)));
        assert_eq!(budget.used(), ResourceAmounts::default());
    }

    #[test]
    fn a_cancelled_budget_stops_before_dispatch() {
        let mut budget = ResourceBudget::new(ResourceLimits {
            totals: ResourceAmounts::default(),
            max_depth: 0,
        });
        budget.cancel();
        assert!(matches!(
            parse_budgeted(b"\x89PNG", &mut budget),
            Err(BudgetError::Cancelled)
        ));
    }
}
