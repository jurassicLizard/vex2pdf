# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

---

## [5.1.1] - 2026-12-29

Numbers and dashes of list entries no longer disappear at page breaks.

### Fixed
- Vulnerabilities keep their number when they move to the next page. The number was missing whenever an entry did not fit on the current page any more. The dashes of ratings, analysis details and tools disappeared in the same way.

### Changed
- 14 reference PDFs changed. They show the numbers and dashes that were missing, everything else in them is the same.

---

## [5.1.0] - 2026-12-29

Four settings choose what a report shows: the score and the vector of each rating, an executive summary, and the file
metadata. With default settings, reports only change where the first three fixes below apply.

### Added
- Settings that show the score and the vector of each rating, both off by default: `VEX2PDF_SHOW_CVSS_SCORE` / `--show-cvss-score` and `VEX2PDF_SHOW_CVSS_VECTOR` / `--show-cvss-vector`. With them, ratings that have a score or a vector but no severity appear in the report too.
- An executive summary that counts the vulnerabilities by severity, off by default: `VEX2PDF_SHOW_SUMMARY` / `--show-summary`.
- `VEX2PDF_SHOW_METADATA` / `--show-metadata`, on by default. When off, the report leaves out the tools, BOM format, specification version, BOM version and serial number.
- `Config` has a field and a builder method for each of these settings.
- Test fixtures `bom_vdr_with_rating_variants.json` and `bom_xml_vdr_with_rating_variants.xml`, with ratings that lack a method, a severity or both.
- README: `VEX2PDF_JSON` and `VEX2PDF_XML`, which switch off one input format each. They were never documented.
- Integration tests `test_output_goes_to_the_current_directory_by_default` and `test_startup_log_names_the_license_option`.

### Fixed
- CycloneDX 1.7 components that have a `versionRange` instead of a version show that range. They appeared as `undefined` under the affected components, and without any version in the component list.
- JSON files that start with a UTF-8 byte-order mark are read. They failed with `expected value at line 1 column 1`. OWASP Dependency-Track has produced such a file. XML files with a mark already worked.
- Ratings without a method no longer show `N/A` if their vector tells the CVSS version. OWASP Dependency-Track 5 leaves the method out of its CVSS v4 ratings, so they appeared as `high (N/A — Source: NVD)`. A method given in the document is never changed.
- The startup log names `--license` for the font license. It still pointed to `VEX2PDF_SHOW_OSS_LICENSES`, an environment variable that no longer exists. The API documentation and the developer notes had the same outdated hint.
- The API documentation refers to `Config::build_with_env_cli()`. It named `Config::build()` and `Config::build_from_env_cli()`, which do not exist, and called `build_with_env_cli()` a legacy function.
- README: without `--output-dir`, PDFs are written to the current directory. Since 4.1.2 the README said next to the input file. The behaviour itself has not changed.

### Changed
- README: the Quick Start links to the GitLab releases page. The GitHub repository is a mirror with outdated releases.
- The two reference PDFs of the CycloneDX 1.7 fixtures changed, because they show a version range. All others are identical to 5.0.0.

---

## [5.0.0] - 2026-12-29

Native support for CycloneDX 1.6 and 1.7. Breaking for library users only, see the
[Migration Guide](docs/MIGRATION.md#4x-to-50). The command line is unchanged.

### Added
- CycloneDX **1.6** and **1.7** documents are read natively, in JSON and XML. Each document is read as the version it declares, and the report shows that version. Fields that are new in 1.6 and 1.7 are accepted but not shown yet.
- CycloneDX **1.3** and **1.4** documents are supported in XML too. Before, only their JSON form was.
- Releases include a CycloneDX 1.6 BOM for each pre-built binary: `vex2pdf-linux-x86_64.cdx.json` and `vex2pdf-windows-x86_64.cdx.json`.
- Test fixtures for both new versions, each as JSON and XML. They are valid against the official schemas and use fields that the previous version does not have.

### Fixed
- **Response actions from JSON documents appear in the report.** They have been missing since the analysis section was introduced in 0.9.0, because `cyclonedx-bom` looked for the key `responses` instead of `response`. XML documents were not affected.
- A property without a `value` no longer makes the conversion fail. The 4.0.0 entry below calls such files spec non-compliant, which is wrong: `value` is optional, and OWASP Dependency-Track leaves it out when it is empty.
- 1.6 JSON documents that give `evidence.identity` as a list, the usual form in that version, are accepted.
- 1.6 XML documents that are not encoded in UTF-8 are read correctly. The compatibility mode garbled their accented characters.

### Changed
- **BREAKING (library)**: Updated `cyclonedx-bom` from `0.8.1` to `0.9.0`. It is part of the public API, through the `vex2pdf::cyclonedx_bom` re-export and `PdfGenerator::generate_pdf`.
- **BREAKING (library)**: `Config`, `CliArgs` and `EnvVarNames` are `#[non_exhaustive]`. `Config` can no longer be built with a struct literal, use `Config::default()` and the builder methods. In return, new options no longer need a major release.
- XML documents with an unsupported version fail with `Unsupported Spec Version '1.2'`, as JSON documents already did.
- XML documents must use the CycloneDX namespace. Before, any namespace containing `1.6` was accepted.
- Nine reference PDFs changed: five report version 1.6 instead of 1.5, and four show response actions. All others are identical to 4.1.2.

### Removed
- The 1.6 compatibility mode, which rewrote 1.6 documents to 1.5 in memory, and its warnings.
- The README claim that reports show the `firstIssued` and `lastUpdated` dates of an analysis. They never did.

### Known Issues
- `cyclonedx-bom` 0.9.0 rejects a few valid JSON documents, listed in the [Developer Notes](docs/DEVELOPER_NOTES.md#known-quirks). Most of them failed before too. New is that some 1.6 documents with `declarations` or `definitions` are rejected: those with data governance, or with a signature that has several signers, a chain or a custom algorithm. 4.1.2 ignored both sections.

---

## [4.1.2] - 2026-12-23

Dependency security update. Rendering is unchanged: all reference PDF checksums are identical to 4.1.1.

### Security
- Updated `serde_json` from `1.0.150` to `1.0.157` and raised the minimum version in `Cargo.toml` to match, clearing three advisories:
  - **RUSTSEC-2026-0650**: parsing a `Value` from untrusted input can overflow the stack.
  - **RUSTSEC-2026-0649**: deserializing `RawValue` from a `Map` skips JSON validation.
  - **RUSTSEC-2026-0659**: a `bool` map key can produce a non-UTF-8 error message.
  - The vex2pdf binaries were not affected. The first two need serde_json's `raw_value` feature, which vex2pdf does not enable, and the third needs a map with `bool` keys, which it does not use. Projects using vex2pdf **as a library** were exposed to RUSTSEC-2026-0650 if anything in their dependency tree enabled `raw_value`: a crafted JSON document could then abort the process.
- Updated `rustix` to `1.1.7` (**RUSTSEC-2026-0486**, a test-only dependency on Linux) and replaced the yanked `pin-project-lite 0.2.17`. Updating `getrandom` removed `anyhow` (**RUSTSEC-2026-0190**) from `Cargo.lock`.
- **RUSTSEC-2026-0187** (`lopdf 0.26.0`, severity 7.5 high) remains. It is pinned through the `genpdf → printpdf` chain and affects PDF *parsing*, while vex2pdf only writes PDFs, so it is not believed to be reachable. Six "unmaintained" advisories remain from the same chain: `encoding`, `lzw`, `rusttype`, `stb_truetype`, `stdweb` and, new since 4.1.1, `chrono` (**RUSTSEC-2026-0543**). Clearing them requires replacing the PDF stack.

### Added
- Integration test `test_nested_raw_value_payload_fails_cleanly`, which feeds the RUSTSEC-2026-0650 payload to the tool and expects an ordinary parse failure. Test builds enable `raw_value` so that the vulnerable path is exercised.
- `.cargo/audit.toml`, and matching entries in `deny.toml`, listing the seven remaining advisories with the reason each is accepted. They no longer fail `cargo audit` or `cargo deny check`, so new findings stand out.

### Changed
- `deny.toml` now allows the permissive licenses already present in the dependency tree: `BSD-3-Clause`, `CC0-1.0`, `MIT-0`, `Unicode-3.0` and `Unlicense`.
- Restructured `README.md`: 712 lines down to 459 (~35% shorter) with no reference information lost. The file had accumulated three audiences in one scroll — evaluator, user and contributor — and opened with 64 lines of positioning before saying what the tool does.
  - Added a **Quick Start** section at the top (install, three invocations, what you get), so the first screen of the crates.io page answers "what is it and how do I run it".
  - Trimmed `## Why vex2pdf?` from 64 lines to 10 and moved it below Quick Start.
  - Grouped the output documentation under a new `## What the Report Contains`, which absorbs the former `## Features` list (it duplicated the analysis section) and holds the vulnerability analysis and nested-component subsections. Analysis states and response actions became tables.
  - Merged `## Overview` into the intro, folded `Prerequisites`, `Linux and Windows Users` and `Mac Users` into `## Installation`, and collapsed the `Log Levels` / `Controlling Log Output` split into a single `## Logging`.
  - Condensed the six per-variable environment subsections into the variable table, which gained an Example column and the two previously undocumented variables (`VEX2PDF_WORKING_PATH`, `VEX2PDF_OUTPUT_DIR`). Only `VEX2PDF_NOVULNS_MSG` and `VEX2PDF_MAX_JOBS` keep prose, since their behaviour needs more than a table cell.
  - Dropped stale "New since vX" annotations; the changelog is the source of truth for when something arrived.
- Moved the `## Migrating to 2.0` section (59 lines) out to **`docs/MIGRATION.md`**, kept in full with its before/after `PdfGenerator` examples and the removed-environment-variable table, plus a pointer to the 3.0.0 and 4.0.0 changes. v2.0.0 is two majors back and this was the fifth-largest section of the README.
- Removed the `## Testing` section (37 lines). It duplicated `docs/DEVELOPER_NOTES.md`, which covers the same ground more thoroughly (test structure, artifacts, checksum-based testing, feature-flag matrix and code coverage); the README now links there instead.
- Replaced the `## Documentation`, `### Developer Notes` and `## Changelog` stubs with a single `## Documentation` list pointing at docs.rs, the developer notes, the migration guide and the changelog.
- Added a pointer to `SECURITY.md` from `## Security Considerations`, which previously had no link to the vulnerability reporting policy.

### Notes
- The headings `## Configuration`, `### Environment Variables`, `### Command-Line Arguments`, `## Fonts Handling` and `## License` were kept verbatim on purpose: their anchors are referenced from `src/lib.rs`, `src/lib_utils/config.rs`, `.gitlab-ci.yml`'s release description, and `tests/integration_tests.rs`, which asserts the `--license` output URL. All internal README links were re-checked after the restructuring.

---

## [4.1.1] - 2026-10-14

Documentation-only patch release. No functional change over 4.1.0: no code, test or rendering
difference, and all reference PDF checksums are identical.

**4.1.0 was tagged but never published to crates.io**, so this is the first published release carrying
the nested CycloneDX component support described under [4.1.0](#410---2026-10-14). Users upgrading from
4.0.0 should read that entry for the behavioural change.

### Added
- `README.md` now discloses the known dependency advisory under `## Security Considerations`: **RUSTSEC-2026-0187** (`lopdf 0.26.0`, stack overflow via deeply nested PDF objects, severity 7.5), why `lopdf` cannot be upgraded (pinned through the `genpdf → printpdf` chain) and why it is assessed as unreachable (the vulnerable path is PDF parsing; vex2pdf only ever writes PDFs). Previously this was recorded only in the changelog, so it was not visible to anyone reading the README or the crates.io page before adopting the crate. The five "unmaintained" advisories from the same chain are listed alongside it.

---

## [4.1.0] - 2026-10-14

### Added
- Nested CycloneDX components are now rendered. CycloneDX allows a component to contain components (`component.components`), a hierarchical representation of a component assembly, and because bom-refs are document-wide a vulnerability's `affects[].ref` may target a component at any depth. Previously only top-level components were indexed, so such a vulnerability rendered `Affected Document Components : [ ]` and nested components never appeared in the components section at all.
  - The affected-components line now names the nested component together with its ancestry, outermost first: `openssl: 3.6.3 (via platform-x: 0.55.2)`, and `zlib: 1.3.1 (via platform-x: 0.55.2 > sdk-y: 8.0)` for deeper nesting. An ancestor without a version renders as its name alone: `libgamma: 1.0 (via platform-z)`.
  - The components section lists nested components immediately after their parent, with the same `(via ...)` marker on the `Name:` line. `Version:` lines are unchanged.
  - Both JSON and XML inputs are covered; the two formats render byte-identically.
- Added test fixtures `bom_vdr_with_nested_components.json` / `.xml` (a three-level assembly plus vulnerabilities targeting a top-level, a nested and a doubly nested component) and `bom_vdr_with_nested_edge_cases.json` / `.xml` (version-less parent, parent without a bom-ref, unresolved reference) under `tests/test_artifacts/bom_src/run_test/` and `run_test_xml/`.
- Added 18 unit tests in `src/pdf/generator.rs` covering the recursive walk, the bom-ref index and the `(via ...)` wording, including fixture-driven tests that assert the exact rendered wording for both formats.
- Added integration test `test_components_section_suppressed_when_show_components_is_off`, the first end-to-end coverage of `-c/--show-components`. The components section is shown by default, so the batch tests already gate the nested rendering; this test covers the opposite direction.

### Changed
- Components are indexed recursively by bom-ref instead of only at the top level. A component without a bom-ref still cannot be referenced, but it is now named as an ancestor of its children. On a duplicate bom-ref the later component continues to win.
- Documents without nesting render exactly as in 4.0.0: all pre-existing entries in `tests/test_artifacts/expected_pdfs_chksums.txt` are unchanged by this release.
- Corrected the stale test counts and the non-existent `run_test_novulns/` fixture directory in `docs/DEVELOPER_NOTES.md`.
- Cleared two `clippy::useless_borrows_in_formatting` findings (`src/files_proc/processor.rs`, `src/pdf/generator.rs`) that newer clippy releases report. CI runs `cargo clippy -- -D warnings`, so these had started failing the pipeline on every branch push; neither change affects behaviour or rendered output.

### Security
- `cargo audit` reports **RUSTSEC-2026-0187** (`lopdf 0.26.0`, stack overflow via deeply nested PDF objects, severity 7.5 high, published 2026-06-21, five days after the 4.0.0 release). The fix requires `lopdf >= 0.42.0`, but `lopdf` is pinned through the `genpdf 0.2.0 → printpdf 0.3.4` chain and cannot be upgraded without replacing the PDF stack, which remains out of scope. The vulnerable code path is PDF *parsing*: vex2pdf only ever writes PDFs and neither `genpdf` nor `printpdf` invokes lopdf's document parser, so the advisory is not believed to be reachable from any vex2pdf functionality.
- The five pre-existing "unmaintained" warnings (`encoding`, `lzw`, `rusttype`, `stb_truetype`, `stdweb`) remain, all from the same chain. A sixth warning, **RUSTSEC-2026-0190** (`anyhow`, unsound `Error::downcast_mut()`), is a `Cargo.lock`-only artifact: `anyhow` is reachable only through wasm-target `wit-bindgen` crates and is never compiled for any target vex2pdf supports.

---

## [4.0.0] - 2026-06-16

### Security
- Refreshed `Cargo.lock` to clear **RUSTSEC-2026-0009** (`time` crate, DoS via stack exhaustion, medium severity 6.8). `time` upgraded from `0.3.44` to `0.3.49` transitively via `cyclonedx-bom`. `cargo audit` now reports zero hard vulnerabilities. Five pre-existing "unmaintained" warnings remain (`encoding`, `lzw`, `rusttype`, `stb_truetype`, `stdweb`); they all originate from the `genpdf → printpdf → lopdf` chain and cannot be cleared without replacing the PDF stack, which is out of scope for this release.

### Fixed
- Fixed silent-success bug where per-file processing failures (e.g. CycloneDX parse errors) were logged but the process still exited with status `0`, causing calling scripts and CI pipelines to treat failed runs as successful. The tool now exits with a non-zero status whenever one or more input files fail to process. This was first observed with VDRs exported from OWASP Dependency-Track, which strips empty-string property values and produces spec non-compliant files (a component property with `name` but no `value`) that `vex2pdf` rightfully rejects.

### Added
- Added `Vex2PdfError::ProcessingFailures(usize)` variant. After all input files have been processed, this variant is returned from `run()` / `ProcessorReady::process()` carrying the number of files that failed. Per-file errors continue to be logged at error level as they occur.
- Added integration test `test_invalid_property_missing_value_returns_nonzero_exit` covering the regression path.
- Added test fixture directory `tests/test_artifacts/bom_src/run_test_invalid/` with `bom_vdr_with_invalid_property.json` reproducing a CycloneDX component property entry whose `value` field is missing.

### Changed
- **BREAKING**: `vex2pdf::run()` now returns `Err(Vex2PdfError::ProcessingFailures(n))` when any input file fails to process, instead of swallowing the result and returning `Ok(())`. Library users who relied on the previous "always Ok unless setup failed" behaviour must update their error handling.
- **BREAKING (CLI)**: The CLI binary now exits with status `1` when any input file fails to process. Scripts that previously depended on the silent-success behaviour will start surfacing these failures.
- Per-file failures are now tallied across worker threads using an `AtomicUsize` so the aggregate count is correct under both the `concurrency` feature and sequential mode.
- Refreshed transitive dependencies via `cargo update`. Notable transitive bumps: `cyclonedx-bom 0.8.0 → 0.8.1`, `time 0.3.44 → 0.3.49`, `uuid 1.18.1 → 1.23.3`, `tempfile 3.23.0 → 3.27.0`, `thiserror 1/2 mixed → 2.0.18`, `strum 0.26 → 0.28`. No direct dependency declarations in `Cargo.toml` were changed.

---

## [3.0.0] - 2026-01-16

### Added
- Added `published date` entry to vulnerability data
- Added `recommendation` entry to vulnerability data

## [2.0.1] - 2025-12-29 

### Note
This release is exactly the same as the, now yanked, v2.0.0 with a major bugfix  that prevented compilation with certain compile-time features

### Removed
- **BREAKING**: Removed deprecated fields from `PdfGenerator` struct that were deprecated in v0.9.0:
  - Removed `_report_title`, `_pdf_meta_name`, `_show_novulns_msg`, `_pure_bom_novulns`, `_show_components`
  - All configuration now exclusively through `Config` struct
- **BREAKING**: Removed lifetime parameter from `PdfGenerator` (changed from `PdfGenerator<'a>` to `PdfGenerator`)
- **BREAKING**: Removed internal concurrency module (`src/lib_utils/concurrency/`)
  - Concurrency now requires explicit `concurrency` feature flag (enabled by default)
  - Users relying on `--no-default-features` will now get sequential processing
- **BREAKING**: Changed default features from `["cli"]` to `["cli", "concurrency"]`
- **BREAKING**: Removed deprecated environment variables (both were deprecated in v0.9.0):
  - Removed `VEX2PDF_SHOW_OSS_LICENSES` environment variable (use `--license` CLI flag instead)
  - Removed `VEX2PDF_VERSION_INFO` environment variable (use `--version` CLI flag instead)
- Removed internal threadpool, worker, and concurrency common modules
- Removed all deprecated `PdfGenerator` struct fields (deprecated since v0.9.0)
- Removed lifetime parameter from `PdfGenerator` struct
- Removed deprecated environment variable enum variants: `ShowOssLicenses` and `VersionInfo`

### Added
- Added `concurrency` feature flag to make concurrent processing optional
- Added `jlizard-simple-threadpool` crate as external dependency for thread pool management
- Added sequential processing fallback when `concurrency` feature is disabled
- Added feature gating to `max_jobs` CLI argument (requires `concurrency` feature)
- Added `cargo-deny` configuration file for auditing purposes

### Changed
- Replaced internal threadpool implementation with external `jlizard-simple-threadpool` crate
- Updated `log` dependency from 0.4.28 to 0.4.29
- Moved `opt-level = 3` from `release-optimized` profile to base `release` profile for better default performance
- Updated README.md with clearer installation instructions for different feature combinations
- Simplified library architecture by removing internal concurrency code
- Expanded CI test coverage to test all feature flag combinations (no-default, cli-only, concurrency-only, all features)
- Changed CI to run tests on all branch pushes including master (previously skipped master)

### Fixed
- Fixed `Gitlab CI` jobs to ignore the readonly test which is problematic on CI containers running as root


---

## [1.0.2] - 2025-11-28

### Added 
- added MSRV after testing with `cargo-msrv`. This is **NOT** a breaking change as installs with incompatible compilers would fail with or without this setting

### Changed
- Updated dependencies
- Improved CHANGELOG.md readability by adding horizontal rules between version sections

### Fixed
- Fixed test failing due to title override fix

---

## [1.0.1] - 2025-11-10

### Added
- Added warning to README.md and DEVELOPER_NOTES.md about PDF checksum differences between debug and release builds
- Added integration tests for new CLI argument parsing and title override functionality

### Fixed
- Fixed CLI arguments not being parsed correctly in `config.rs` (`Config::build_from_env_cli()` method)

### Changed
- Updated README.md installation section with separate instructions for CLI tool vs library usage
- Added library installation documentation with `cargo add --no-default-features` for pure library use without CLI dependencies

---

## [1.0.0] - 2025-11-10

### Added
- Added `blake3` crate as dev-dependency for checksum-based testing
- Added checksum-based PDF validation using BLAKE3 hashing of normalized content
- Added `normalize_pdf_content()` utility function to strip dynamic PDF elements (timestamps, IDs, UUIDs)
- Added `calculate_normalized_checksum()` utility function for BLAKE3 hash computation
- Added `assert_pdf_checksum_matches()` test utility for checksum validation
- Added `generate_checksums` example program to regenerate checksums from reference PDFs
- Added `tests/test_artifacts/expected_pdfs_chksums.txt` with BLAKE3 checksums of all 17 reference PDFs
- Added `cli` feature flag (enabled by default) to make CLI dependencies optional for library users
- Added `required-features = ["cli"]` to binary target and integration tests in Cargo.toml

### Changed
- Changed integration tests from binary PDF comparison to checksum-based validation
- Changed `Cargo.toml` exclude to only exclude `tests/test_artifacts/expected_pdfs/` instead of entire `tests/` directory
- Changed `clap` and `env_logger` to optional dependencies, only included when `cli` feature is enabled
- Changed `cli_args` module to be conditional on `cli` feature
- Changed `Config::build_with_env_cli()` to be conditional on `cli` feature
- Updated [README.md](README.md) Testing section to describe checksum-based approach and feature flag testing
- Updated [DEVELOPER_NOTES.md](docs/DEVELOPER_NOTES.md) to document checksum-based testing and feature flag methodology
- Updated [.gitlab-ci.yml](.gitlab-ci.yml) to test both with and without CLI feature
- Tests now work seamlessly from both git repository and crates.io packages without requiring reference PDFs
- Library can now be used without CLI dependencies via `default-features = false`

### Removed
- Removed debug vs release build testing caveat from [DEVELOPER_NOTES.md](docs/DEVELOPER_NOTES.md)
- Removed crates.io testing limitations from documentation
- Removed deprecated `Config::build()` function (use builder pattern or `Config::build_with_env_cli()` instead)

### Fixed
- Fixed test inconsistencies between debug and release builds by using normalized checksums instead of binary comparison
- Fixed package size issue by excluding 42MB of reference PDFs while keeping full test functionality

## [0.9.1] - 2025-10-29

### Added
- Added builder pattern methods to `Config` struct for flexible configuration:
  - `working_path()` - Set input directory
  - `output_dir()` - Set output directory
  - `show_novulns_msg()` - Control "no vulnerabilities" message display
  - `file_types_to_process()` - Control JSON/XML processing
  - `pure_bom_novulns()` - Treat as pure BOM
  - `show_components()` - Show/hide components list
  - `report_title()` - Set custom report title
  - `pdf_meta_name()` - Set custom PDF metadata
  - `max_jobs()` - Set concurrent job limit
- Added `Config::build_from_env_cli()` method for CLI applications to parse arguments and environment variables
- Added comprehensive documentation for builder pattern usage with examples
- Added unit tests for `Config` builder pattern methods
- Added PDF examples section to [README](README.md)
- Added `--license` / `-L` CLI argument to display OSS licenses and exit, replacing `VEX2PDF_SHOW_OSS_LICENSES` environment variable
- Added `long_version` text to clap showing copyright notice on `--version`
- Added `Default` derive to `CliArgs` struct for simplified test setup
- Added `VoluntaryLicenseDisplayInterruption` error variant to signal voluntary execution interruption (e.g., for license display)
- Added `show_full_licenses()` as public function in lib.rs for CLI use
- Added `get_version_info()` const function in `run_utils` to provide shared version/copyright text for both CLI and startup logs
- Added integration tests for `--license` flag output and error handling
- Added integration tests for `--version` output and version info display on startup

### Removed
- Removed `show_oss_licenses` field from `Config` struct (deprecated in 0.8.2, now replaced with `--license` CLI flag)
- Removed `show_oss_licenses()` builder method from `Config` (deprecated in 0.8.2, now replaced with `--license` CLI flag)
- Removed `print_copyright()` function from `run_utils` (replaced with clap's `long_version` text)
- Removed `VEX2PDF_SHOW_OSS_LICENSES` environment variable support (deprecated in 0.8.2, now replaced with `--license` CLI flag)
- Removed `VEX2PDF_VERSION_INFO` environment variable support (deprecated in 0.8.2, use `--version` flag instead)
- Removed automatic version/copyright printing on startup 

### Changed
- Updated `Config` module documentation to feature builder pattern as primary API for library users
- Updated `lib.rs` Quick Start example to demonstrate builder pattern
- Updated documentation to clarify separation between CLI and library usage patterns
- Changed `Config::build()` to delegate to new `build_from_env_cli()` implementation
- Simplified test code in `cli_args.rs` using `CliArgs::default()` with struct update syntax

### Deprecated
- Deprecated `Config::build()` in favor of builder pattern and `Config::build_from_env_cli()` to avoid forcing CLI behavior on library users (will be removed in a future release)

### Fixed
- Fixed integration tests note in [README](README.md)
- Fixed minor documentation and linting issues

---

## [0.9.0] - 2025-10-27

### Added
- Added cli arguments without changing the default behaviour of the application which is to automatically scan the current directory upon execution and work in one depth
- Added cli arguments to env variable handling making cli arguments override environment variables
- Added support for single-file processing instead of automatic batch processing. The default is still to scan automatically and batch process all files in the working directory
- Added aggressive optimization profile for CI builds in Cargo.toml
- Added re-export paths for some crate paths to simplify things for consumers
- Added `VEX2PDF_OUTPUT_DIR` environment variable to override destination directory
- Added Processor and Renderer trait system for improved extensibility
- Added `--max-jobs` CLI argument to control concurrent processing (1 for single-threaded, 2-255 for specific job count, 0 or unset for max parallelism)
- Added `VEX2PDF_MAX_JOBS` environment variable to configure concurrency (CLI argument takes precedence)
- Added custom threadpool implementation for fine-grained control over worker lifecycle, logging, and error handling
- Added single-threaded mode (`--max-jobs 1`) for debugging and sequential processing with graceful fallback
- Added graceful threadpool shutdown that waits for all jobs to complete
- Added handling for working with single files
- Added handling for a distinct working directory definition
- Added handling for passing an input path or file whichever is needed. This is optional and the tool reverts to default behaviour if this option is not used
- Added integration tests for PDF generation covering JSON/XML inputs, VEX/VDR formats, analysis states, and edge cases
- Added threading integration tests (`tests/threading_integration_tests.rs`) to verify concurrency modes from user perspective via CLI
- Added unit tests for threadpool module (creation modes, single/multi-threaded execution, graceful shutdown)
- Added unit tests for worker module (creation, job execution, shutdown on channel close)
- Added unit tests for processor module (creation, state management, Send trait verification)
- Added test helper utilities in `tests/common.rs` to reduce code duplication across test files
- Added conditional PDF content comparison in tests using `#[cfg(debug_assertions)]` to handle binary differences between debug and release builds
- Added `#![forbid(unsafe_code)]` to library code to enforce memory safety
- Added a vulnerability analysis section to PDF reports displaying CycloneDX analysis data with color-coded states and responses
- Added color-coded analysis state indicators (Exploitable=red, Resolved=green, In Triage=orange, False Positive=blue, Not Affected=green, Resolved With Pedigree=dark green)
- Added color-coded response action indicators (Update/Rollback=blue, Workaround Available=orange, Can Not Fix/Will Not Fix=red)
- Added utility functions for analysis formatting (`get_style_analysis_state`, `get_style_analysis_response`, `get_styled_vector_as_paragraph`, `get_formatted_key_val_text`, `prettify_string_analysis`)
- Added unit tests for analysis utility functions in generator module
- Added structured logging system using `log` and `env_logger` crates with intelligent output routing (info/debug → stdout, warn/error → stderr)
- Added compile-time debug log stripping in release builds for improved performance and binary size
- Added default info-level logging without requiring RUST_LOG environment variable configuration

### Fixed
- Fixed GitLab CI not able to test due to missing rustup dependencies
- Fixed GitLab CI test failures when running as root by skipping readonly directory permission test in gitlab-ci environments
- Fixed the rendering issue for the newline character

### Changed
- Changed Env_vars as_str() method to be const to allow some compile time operations
- Changed signature of `vex2pdf::pdf::generator::PdfGenerator::new(Option<'a str>, Option<'a str>, bool, bool, bool)` to `PdfGenerator::new(Arc<crate::lib_utils::config::Config>)`
- Changed signature of `vex2pdf::run(config: &Config)` to `crate::run(config::Config)`, i.e. run now owns the configuration struct
- Changed signature of `vex2pdf::utils::get_output_pdf_path` to return a `Result<T,E>`
- Migrated from `println!`/`eprintln!` statements to structured logging with log levels (error, warn, info, debug)
- Changed log output routing: informational logs now go to stdout, errors and warnings to stderr for better Unix compatibility
- Updated README.md with `--max-jobs` CLI argument documentation, usage examples, and `VEX2PDF_MAX_JOBS` environment variable details
- Updated DEVELOPER_NOTES.md with threading implementation details, test structure documentation, and debug vs release testing behavior

### Deprecated
- `VEX2PDF_VERSION_INFO` is now replaced with a cli argument and has entered a deprecation phase (will be removed by the next minor release)
- `VEX2PDF_SHOW_OSS_LICENSES` is now replaced with a cli argument and has entered a deprecation phase (will be removed by the next minor release)

---

## [0.8.2] - 2025-09-10

### Added
- Added GitLab CI yml file for automatic binary releases
- Added VEX2PDF CycloneDX Bill of Materials title rendering when running in Pure BoM mode with `VEX2PDF_PURE_BOM_NOVULNS=true`
- Added version string rendering for Metadata Tools
- Added version string rendering for Metadata Component
- Added various updates and fixes to the README.md

---

## [0.8.1] - 2025-09-10

### Added
- Added `VEX2PDF_SHOW_COMPONENT` environment variable to restore possibility to show a flat components list as well as the vulnerabilities and associated affected components

### Fixed
- Updated [Readme](README.md) to make it more obvious that the tool also handles vdr as well as vex and bom
- Fixed wrong default value in [Readme](README.md) for the `VEX2PDF_PURE_BOM_NOVULNS` to `false`
- Fixed Regression where it is no longer possible to show components as well as vulnerabilities. It is now possible
to show both through the `VEX2PDF_SHOW_COMPONENTS` environment variable which is set by default to true

---

## [0.8.0] - 2025-09-09

### Added
- Added `VEX2PDF_PURE_BOM_NOVULNS` environment variable to control whether we show only the components (CycloneDX BoM) instead of the full vulnerability list (CycloneDX-VEX)
- Changed Behaviour of the Vulnerability section renderer to also show affected components

### Fixed
- Fixed Readme.md Section chapter hierarchy for the Changelog chapter

### Changed
- Updated Readme.md with `VEX2PDF_PURE_BOM_NOVULNS` environment variable information
- Migrated repository to new GitLab space
- Changed Readme.md with new notice on Binary releases
- Changed Vulnerability section handling to deal with the new component handling
- Updated styles of some sections of the PDF to enhance visibility

---

## [0.7.1] - 2025-06-11

### Added
- Added Source Detail information for the severity rating output

### Removed
- Removed License.md file and integrated it in the README.md due to dual licensing
  (LICENSE-MIT and LICENSE-APACHE files now take that role)

### Changed
- Updated Readme.md with dual-licensing details

### Fixed
- Fixed formatting of Apache 2.0 license text
- Fixed minor typo and missing date in Changelog.md
- Fixed `VEX2PDF_SHOW_OSS_LICENSES` env variable handlers to show updated license information

---

## [0.7.0] - 2025-05-28

### Added
- Added `VEX2PDF_REPORT_TITLE` environment variable to override the default report title
- Added `VEX2PDF_PDF_META_NAME` environment variable to override the PDF metadata title
- Added ability to customize report titles via environment variables

### Removed
- Removed old fonts handling completely which has been replaced with embedded fonts
- Removed deprecated functions from documentation

### Changed
- Upgraded license from MIT to `MIT OR Apache 2.0` at the user's discretion

---

## [0.6.2] - 2025-05-22

### Fixed
- Fixed minor documentation issue that is causing some tests to fail

---

## [0.6.1] - 2025-05-22

### Changed
- Updated [Readme](README.md)

### Added
- Made liberation-fonts embedded in the binary
- Added the VEX2PDF_SHOW_OSS_LICENSES environment variable for showing relevant OSS Licenses
- Added the VEX2PDF_VERSION_INFO environment variable in order to make version info optional

### Deprecated
- the VEX2PDF_FONTS_PATH environment variable is now deprecated. Starting from 0.7.0 we will only rely on embedded fonts to make
the software more portable and simplify the code
- Old fonts handling is now deprecated, and in the future only embedded fonts will be used

---

## [0.6.0] - 2025-05-20

### Changed
- Major internal code reorganization for better maintainability
- Added XML parsing capability
- Added centralized configuration in preperation for extending environment variables to provide further options
- No changes to the public API

---

## [0.5.0] - 2025-05-15

### Added
- `VEX2PDF_NOVULNS_MSG` environment variable to control visibility of 'No Vulnerabilities reported' message
- `VEX2PDF_FONTS_PATH` environment variable to override liberation-fonts directory

### Changed
- Standardized and centralized environment variable naming and handling
- Improved user control over output formatting for cleaner reports
- Refactored font handling code to its own module

### Documentation
- Documented all environment variables in configuration section

---

## [0.4.0] - 2025-04-24

### Changed
- Migrated to cyclonedx-bom official crate for model definitions
- Removed old cyclonedx model definitions

### Added
- Added support for 1.6 BOMs until upstream adds it
- Added verbose error output for font failures

---

## [0.3.0] - 2025-04-23

### Fixed
- Schema issue with the metadata object
- Tools field under metadata to be fully compliant with 1.5 or 1.6 specs of CycloneDX
- Various formatting issues

---

## [0.2.0] - 2025-04-23

### Fixed
- Advisory fields marked as optional to not fail when they do not exist (as per the CycloneDX spec)

---

## [0.1.0] - 2025-04-22

### Added
- Initial public release
- File exclusion functionality
- Documentation and license information

