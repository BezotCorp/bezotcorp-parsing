//! Cursor-based text parsing, unified diff path extraction, and lightweight date validation.
//!
//! # Example
//!
//! ```
//! use bezotcorp_parsing::parse_unified_diff_touched_path_strings;
//!
//! let diff = "--- a/src/lib.rs\n+++ b/src/lib.rs\n";
//!
//! let paths = parse_unified_diff_touched_path_strings(diff);
//!
//! assert_eq!(paths, vec!["src/lib.rs"]);
//! ```

pub mod cursor;
pub mod cursor_position;
pub mod date_parser;
pub mod diff_parser;

pub use cursor::Cursor;
pub use cursor_position::CursorPosition;
pub use date_parser::parse_date;
pub use diff_parser::{parse_unified_diff_touched_path_strings, parse_unified_diff_touched_paths};
