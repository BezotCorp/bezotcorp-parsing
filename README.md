# bezotcorp-parsing

**English** · [Français](i18n/fr/README.md)

Cursor-based text parsing, unified diff path extraction, and lightweight date validation.

## Installation

```toml
[dependencies]
bezotcorp-parsing = "0.1.0"
```

## Example

```rust
use bezotcorp_parsing::parse_unified_diff_touched_path_strings;

let diff = "--- a/src/lib.rs\n+++ b/src/lib.rs\n";

let paths = parse_unified_diff_touched_path_strings(diff);

assert_eq!(paths, vec!["src/lib.rs"]);
```

## Text cursor

`Cursor` tracks the current position, line, and column.
A saved `CursorPosition` can be restored during parsing.

## Unified diffs

The diff utilities extract paths from supported `+++ b/` headers
and remove duplicate entries while preserving their first occurrence.

Deleted files and other diff header formats may require separate handling.

## Date validation

`parse_date` checks the date format and individual component ranges.

It does not validate every calendar combination.
For example, February 30 can pass this lightweight check.

Use `bezotcorp-calendar` when full calendar validation is required.

## Documentation

- [Documentation](documentation/TOC.md)

## License

[Apache-2.0](LICENSE)
