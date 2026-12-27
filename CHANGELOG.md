# Changelog

All notable changes to `spatie-simple-excel` will be documented in this file.

## 1.0.5 - 2026-12-27

- Refresh locked dependencies and update spatie-spreadsheet-ods to 1.0.3.
- Add FromStr support to ODS references and validation display settings while retaining TryFrom conversions for existing callers. This fixes Rust 1.101 Clippy checks.

## 1.0.4 - 2026-12-16

- Update rust_xlsxwriter to 0.106 for formula, grouping and formatting fixes. Re-exported rust_xlsxwriter types, including `Format` and XLSX errors, now come from 0.106; callers using the native writer should update matching dependencies.

## 1.0.3 - 2026-12-16

- Update calamine to 0.40 for malformed spreadsheet handling fixes. Re-exported calamine types now come from 0.40; callers using the native reader should update matching dependencies.
- ODS error cells now produce `Value::Error` instead of `Value::String`, matching XLSX error cells.

## 1.0.2 - 2026-12-01

- Return `SimpleExcelReader` directly from `create_with_type`, without an infallible `Result` wrapper. Remove `?` or `.unwrap()` after this constructor when upgrading from 1.0.1. Extension-detecting `create` remains fallible.
- Preserve fractional ODS durations down to nanoseconds instead of scaling milliseconds incorrectly or truncating precision.
- Read and write negative ODS durations through `spatie-spreadsheet-ods` 1.0.2.
- Borrow existing header keys when calling value formatters instead of cloning them.

## 1.0.1 - 2026-11-30

- Update dependencies and publish `spatie-spreadsheet-ods` 1.0.1 with the nom 8 parser migration.
- Public type changes: re-exported calamine types now come from 0.39 and rust_xlsxwriter types, including `Format` and XLSX errors, from 0.105. Callers using the native engines must update matching dependencies.
- ODS public error variants and conversions now use quick-xml 0.42, ZIP 9.9, base64 0.23 and nom 8 types. Remove conversions from kparse `TokenizerError`, including nom_locate `LocatedSpan` forms.

## 1.0.0 - 2026-11-24

- Initial Rust port with CSV, XLSX and ODS reading and writing, header and value transformations, multiple sheets, styles, formulas and download sinks.
- Streaming CSV and constant-memory XLSX exports, with explicit documentation of spreadsheet reading and ODS memory costs.
