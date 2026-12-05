#![forbid(unsafe_code)]

pub use hexscope_inflate::bits;
#[cfg(feature = "audio")]
pub mod audio;
mod bmff;
pub mod cfb;
pub mod clean;
mod clock;
pub mod coverage;
pub mod crc32;
pub mod crypto;
mod deflate;
pub mod docs;
pub mod document;
pub mod eml;
pub mod exif;
pub mod facts;
pub mod film;
pub mod finding_kinds;
mod fixed;
pub mod gif;
mod gzip;
pub mod heif;
mod icc;
#[cfg(feature = "audio")]
mod ogg_crc;
/// DEFLATE and zlib, from their own crate: see `hexscope-inflate`.
pub use hexscope_inflate as inflate;
pub mod jpeg;
pub mod map;
pub mod model;
pub mod mosaic;
pub mod naming;
pub mod pdf;
pub mod png;
pub mod policy;
pub mod reader;
pub mod receipt;
pub mod repair;
pub mod resource;
pub mod rtf;
pub mod strings;
pub mod summary;
pub mod svg;
pub mod tiff;
pub mod verification;
pub mod video;
pub mod wasm;
pub mod webp;
pub mod zip;

pub use document::{BudgetedDocument, Document, Format, parse, parse_budgeted};
pub use model::{ByteRange, Node, NodeId, NodeKind, ParseTree, Value};
pub use png::{PngDocument, parse_png};
pub use reader::{ReadError, Reader};
