# Changelog

All notable changes to `spatie-simple-excel` will be documented in this file.

## 1.0.1 - 2026-11-30

- Update dependencies and publish `spatie-spreadsheet-ods` 1.0.1 with the nom 8 parser migration.
- Public type changes: re-exported calamine types now come from 0.39 and rust_xlsxwriter types, including `Format` and XLSX errors, from 0.105. Callers using the native engines must update matching dependencies.
- ODS public error variants and conversions now use quick-xml 0.42, ZIP 9.9, base64 0.23 and nom 8 types. Remove conversions from kparse `TokenizerError`, including nom_locate `LocatedSpan` forms.

## 1.0.0 - 2026-11-24

- Initial Rust port with CSV, XLSX and ODS reading and writing, header and value transformations, multiple sheets, styles, formulas and download sinks.
- Streaming CSV and constant-memory XLSX exports, with explicit documentation of spreadsheet reading and ODS memory costs.
