# Migration Guide

## 4.x to 5.0

### For CLI Users

**No changes required.** Options, environment variables and exit codes are the same. Two things look
different in the PDF: 1.6 documents are reported as version 1.6 instead of 1.5, and response actions from
JSON documents are shown.

### For Library Users

#### `cyclonedx-bom` is now 0.9

vex2pdf re-exports `cyclonedx_bom`, and `PdfGenerator::generate_pdf` takes its `Bom`. If your project
depends on `cyclonedx-bom` directly, update it to 0.9 as well, or use `vex2pdf::cyclonedx_bom` so that both
always match.

The methods with a version in their name are gone:

| Before | After |
|---|---|
| `Bom::parse_from_json_v1_5(reader)` | `Bom::parse_from_json(reader)`, which detects the version |
| `Bom::parse_from_xml_v1_5(reader)` | `Bom::parse_from_xml_with_version(reader, SpecVersion::V1_5)` |
| `bom.output_as_json_v1_5(&mut out)` | `bom.output_as_json(&mut out, SpecVersion::V1_5)` |
| `bom.output_as_xml_v1_5(&mut out)` | `bom.output_as_xml(&mut out, SpecVersion::V1_5)` |

Some structs have new fields and some enums have new variants, for example `Component` and `SpecVersion`.

#### `Config` starts from its defaults

`Config`, `CliArgs` and `EnvVarNames` are now `#[non_exhaustive]`, so that new options no longer need a
major release. `Config { .. }` does not compile outside of vex2pdf any more. Use the builder methods:

**Before (4.x):**
```rust
let config = Config {
    show_components: false,
    report_title: Some("Custom title".to_string()),
    ..Config::default()
};
```

**After (5.0):**
```rust
let config = Config::default()
    .show_components(false)
    .report_title("Custom title");
```

A `match` on `EnvVarNames` needs a `_` arm.

## 1.x to 2.0

Version 2.0.0 introduces breaking changes to improve the library architecture and provide more flexibility. Most users won't need to make any changes.

### For CLI Users

**No changes required!** The CLI interface remains unchanged. All default features (CLI + concurrency) are enabled by default.

### For Library Users

#### If you're using default features
**No changes required!** Your code will continue to work as-is.

#### If you're using `--no-default-features`
Version 2.0 introduces a new `concurrency` feature that's enabled by default. If you're using `--no-default-features`, you now have two options:

**Option 1: Add concurrency back** (recommended for most use cases)
```bash
# Update your Cargo.toml or installation command
cargo add vex2pdf --no-default-features --features concurrency
```

**Option 2: Use sequential processing** (simpler, no threading)
```bash
# No changes needed - files will now process sequentially
cargo add vex2pdf --no-default-features
```

#### If you're using the `PdfGenerator` API directly
The `PdfGenerator` struct no longer has a lifetime parameter:

**Before (v1.x):**
```rust
let generator: PdfGenerator<'_> = PdfGenerator::new(config);
```

**After (v2.0):**
```rust
let generator: PdfGenerator = PdfGenerator::new(config);
// Or simply let type inference handle it:
let generator = PdfGenerator::new(config);
```

#### Environment Variable Changes
If you were using these deprecated environment variables, switch to CLI flags:

| Removed Variable | Replacement |
|------------------|-------------|
| `VEX2PDF_SHOW_OSS_LICENSES=true` | `vex2pdf --license` |
| `VEX2PDF_VERSION_INFO=true` | `vex2pdf --version` |

### What Changed Internally

- **Concurrency is now optional**: The `concurrency` feature flag allows you to choose between concurrent (faster) or sequential (simpler) processing
- **External threadpool**: Replaced internal implementation with `jlizard-simple-threadpool` for better maintainability
- **Cleaner API**: Removed deprecated fields from `PdfGenerator` struct (deprecated since v0.9.0)

For a complete list of changes, see the [CHANGELOG.md](../CHANGELOG.md#201---2025-12-29).

---

Released after 2.0: see the [Changelog](../CHANGELOG.md) for 3.0.0 (vulnerability `published` date and
`recommendation` fields) and 4.0.0, which is **breaking for library users**: `run()` and
`ProcessorReady::process()` now return `Err(Vex2PdfError::ProcessingFailures(n))` instead of silently
returning `Ok(())` when input files fail, and the CLI exits non-zero in that case.
