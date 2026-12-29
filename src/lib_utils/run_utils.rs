use crate::lib_utils::errors::Vex2PdfError;
use cyclonedx_bom::errors::XmlReadError;
use cyclonedx_bom::prelude::{Bom, SpecVersion};
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

/// Returns the application version and copyright text.
///
/// This is used both for clap's `long_version` output and for displaying
/// version information at startup.
pub const fn get_version_info() -> &'static str {
    concat!(
        "vex2pdf ",
        env!("CARGO_PKG_VERSION"),
        " - CycloneDX (VEX) to PDF Converter\n",
        "Copyright (c) 2025 Salem B. - MIT Or Apache 2.0 License"
    )
}

/// Namespace of a CycloneDX XML document, up to the spec version that ends it.
const CYCLONEDX_NAMESPACE_PREFIX: &str = "http://cyclonedx.org/schema/bom/";

/// Parses an XML file into a CycloneDX Bom object.
///
/// The spec version is taken from the namespace of the document. Every version known to
/// [`SpecVersion`] is supported.
pub(crate) fn parse_vex_xml<P: AsRef<Path>>(path: P) -> Result<Bom, Box<dyn Error>> {
    let content = fs::read(path)?;

    // cyclonedx-bom detects the version of a JSON document but has to be told the version of an
    // XML one. It checks the namespace on the root element, so a wrong guess fails right away and
    // the error names the version to use.
    match Bom::parse_from_xml_with_version(&content[..], SpecVersion::V1_5) {
        Err(XmlReadError::InvalidNamespaceError {
            actual_namespace: Some(namespace),
            ..
        }) if namespace.starts_with(CYCLONEDX_NAMESPACE_PREFIX) => {
            let version: SpecVersion = namespace[CYCLONEDX_NAMESPACE_PREFIX.len()..].parse()?;
            Ok(Bom::parse_from_xml_with_version(&content[..], version)?)
        }
        other => Ok(other?),
    }
}

/// UTF-8 byte-order mark. Some tools write it in front of the document.
const UTF8_BYTE_ORDER_MARK: &[u8] = b"\xEF\xBB\xBF";

/// Parses a JSON file into a CycloneDX Bom object.
///
/// The spec version is taken from the `specVersion` field. Every version known to
/// [`SpecVersion`] is supported. A leading byte-order mark is ignored, which RFC 8259 allows.
/// `serde_json` would reject it. The XML parser copes with it by itself.
pub(crate) fn parse_vex_json<P: AsRef<Path>>(path: P) -> Result<Bom, Box<dyn Error>> {
    let content = fs::read(path)?;
    let json = content
        .strip_prefix(UTF8_BYTE_ORDER_MARK)
        .unwrap_or(&content);

    Ok(Bom::parse_from_json(json)?)
}

/// Constructs an output PDF path based on the input file path.
///
/// Creates a new path with the same base name as the input file but with a .pdf extension.
/// Used internally to determine where to save generated PDF files.
///
/// ## Arguments
/// - dest_dir : Path to build from **Optional**
/// - file_path : file path to convert from
///
/// ## Behavior
///
/// - If `dest_dir` is `None`, replaces the input file's extension with `.pdf` in the same directory
/// - If `dest_dir` is `Some(dir)` and is a directory, creates the PDF in that directory with the input file's base name
/// - If `dest_dir` is `Some(file)` and is a file, returns an error
///
/// ## Examples
///
/// ```rust
/// use std::path::PathBuf;
/// use vex2pdf::lib_utils::run_utils;
///
/// let path = PathBuf::from("/tmp/file.json");
///
/// // No dest_dir: PDF goes in same directory as input
/// assert_eq!(
///     run_utils::get_output_pdf_path(None, &path).unwrap(),
///     PathBuf::from("/tmp/file.pdf")
/// );
///
/// // dest_dir is a directory: PDF goes in that directory
/// assert_eq!(
///     run_utils::get_output_pdf_path(Some(PathBuf::from("/tmp/output").as_path()), &path).unwrap(),
///     PathBuf::from("/tmp/output/file.pdf")
/// );
/// ```
pub fn get_output_pdf_path(
    dest_dir: Option<&Path>,
    file_path: &Path,
) -> Result<PathBuf, Vex2PdfError> {
    let file_stem = file_path
        .file_stem()
        .ok_or_else(|| Vex2PdfError::InvalidFileStem(file_path.to_path_buf()))?;

    let pdf_name = format!("{}.pdf", file_stem.to_string_lossy());

    match dest_dir {
        None => Ok(file_path.with_file_name(pdf_name)),
        Some(out_dir) if out_dir.is_file() => {
            Err(Vex2PdfError::InvalidOutputDir(out_dir.to_path_buf()))
        }
        Some(out_dir) => Ok(out_dir.join(&pdf_name)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cyclonedx_bom::prelude::Component;
    use tempfile;
    use tempfile::env::temp_dir;
    use tempfile::NamedTempFile;

    #[test]
    fn test_path_build_no_dest_dir() {
        let path = PathBuf::from("/tmp/file.json");

        // No dest_dir: PDF should be in same directory as input
        assert_eq!(
            get_output_pdf_path(None, path.as_path()).unwrap(),
            PathBuf::from("/tmp/file.pdf")
        );
    }

    #[test]
    fn test_path_build_with_dest_dir() {
        let path = PathBuf::from("/tmp/file.json");

        // dest_dir provided: PDF should be in dest_dir with input's base name
        assert_eq!(
            get_output_pdf_path(
                Some(PathBuf::from("/tmp/test_path").as_path()),
                path.as_path()
            )
            .unwrap(),
            PathBuf::from("/tmp/test_path/file.pdf")
        );

        assert_eq!(
            get_output_pdf_path(Some(PathBuf::from("/output/dir").as_path()), path.as_path())
                .unwrap(),
            PathBuf::from("/output/dir/file.pdf")
        );
    }

    #[test]
    fn test_path_build_real_dir_pdf() {
        let path = PathBuf::from("/tmp/file.json");
        let new_dest_path = temp_dir();

        // Real directory: PDF should be created inside it
        assert_eq!(
            get_output_pdf_path(None, path.as_path()).unwrap(),
            PathBuf::from("/tmp/file.pdf")
        );
        assert_eq!(
            get_output_pdf_path(Some(new_dest_path.as_path()), path.as_path()).unwrap(),
            new_dest_path.join("file.pdf")
        );
    }

    #[test]
    fn test_path_build_file_as_dest_dir_fails() {
        let path = PathBuf::from("/tmp/file.json");
        let fake_file = NamedTempFile::new().unwrap();

        // Passing a file as dest_dir should return an error
        let result = get_output_pdf_path(Some(fake_file.path()), path.as_path());
        assert!(result.is_err());
    }

    // --- spec versions and parsing ------------------------------------------------

    /// Every spec version the tool reads, in both input formats.
    const SUPPORTED_SPEC_VERSIONS: [&str; 5] = ["1.3", "1.4", "1.5", "1.6", "1.7"];

    const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/test_artifacts/bom_src");

    /// Writes `content` to a temporary file and parses it with `parse`.
    fn parse_content(
        content: &str,
        parse: fn(PathBuf) -> Result<Bom, Box<dyn Error>>,
    ) -> Result<Bom, String> {
        let file = NamedTempFile::new().expect("failed to create temporary file");
        fs::write(file.path(), content).expect("failed to write temporary file");
        parse(file.path().to_path_buf()).map_err(|err| err.to_string())
    }

    fn parse_minimal_json(version: &str) -> Result<Bom, String> {
        parse_content(
            &format!(r#"{{"bomFormat":"CycloneDX","specVersion":"{version}","version":1}}"#),
            parse_vex_json,
        )
    }

    fn parse_minimal_xml(version: &str) -> Result<Bom, String> {
        parse_content(
            &format!(
                r#"<bom xmlns="http://cyclonedx.org/schema/bom/{version}" version="1"></bom>"#
            ),
            parse_vex_xml,
        )
    }

    /// Parses both halves of a fixture that exists as JSON and as XML.
    fn parse_fixture_pair(name: &str) -> [(&'static str, Bom); 2] {
        let json = format!("{FIXTURES}/run_test/bom_vdr_with_{name}.json");
        let xml = format!("{FIXTURES}/run_test_xml/bom_xml_vdr_with_{name}.xml");

        [
            ("JSON", parse_vex_json(json).expect("JSON must parse")),
            ("XML", parse_vex_xml(xml).expect("XML must parse")),
        ]
    }

    fn component(bom: &Bom, index: usize) -> &Component {
        &bom.components.as_ref().expect("no components").0[index]
    }

    fn component_names(bom: &Bom) -> Vec<String> {
        bom.components
            .iter()
            .flat_map(|components| &components.0)
            .map(|component| component.name.to_string())
            .collect()
    }

    /// The response actions of each vulnerability: `(id, responses)`.
    fn analysis_responses(bom: &Bom) -> Vec<(String, Vec<String>)> {
        bom.vulnerabilities
            .iter()
            .flat_map(|vulnerabilities| &vulnerabilities.0)
            .map(|vulnerability| {
                let responses = vulnerability
                    .vulnerability_analysis
                    .iter()
                    .flat_map(|analysis| &analysis.responses)
                    .flatten()
                    .map(ToString::to_string)
                    .collect();

                let id = vulnerability.id.as_ref().map(ToString::to_string);
                (id.unwrap_or_default(), responses)
            })
            .collect()
    }

    fn responses(expected: &[(&str, &[&str])]) -> Vec<(String, Vec<String>)> {
        expected
            .iter()
            .map(|(id, actions)| {
                let actions = actions.iter().map(ToString::to_string).collect();
                (id.to_string(), actions)
            })
            .collect()
    }

    #[test]
    fn test_every_spec_version_is_read_as_itself() {
        let mut mismatches = Vec::new();

        for version in SUPPORTED_SPEC_VERSIONS {
            for (format, parsed) in [
                ("JSON", parse_minimal_json(version)),
                ("XML", parse_minimal_xml(version)),
            ] {
                let read_as = parsed.map(|bom| bom.spec_version.to_string());
                if read_as.as_deref() != Ok(version) {
                    mismatches.push(format!("{format} {version} was read as {read_as:?}"));
                }
            }
        }

        assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
    }

    #[test]
    fn test_unsupported_spec_versions_are_named_in_the_error() {
        for version in ["1.2", "1.8"] {
            for (format, parsed) in [
                ("JSON", parse_minimal_json(version)),
                ("XML", parse_minimal_xml(version)),
            ] {
                let error = parsed.expect_err("version must be rejected");
                assert!(
                    error.contains(&format!("Unsupported Spec Version '{version}'")),
                    "{format} {version} gave: {error}"
                );
            }
        }
    }

    #[test]
    fn test_xml_with_a_foreign_namespace_is_rejected() {
        let error = parse_content(
            r#"<bom xmlns="http://example.com/not-cyclonedx/1.6" version="1"></bom>"#,
            parse_vex_xml,
        )
        .expect_err("foreign namespace must be rejected");

        assert!(error.contains("not-cyclonedx"), "got: {error}");
    }

    #[test]
    fn test_leading_byte_order_mark_is_ignored() {
        let artifacts = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/test_artifacts/bom_src/");
        let json = format!("{artifacts}run_test/bom_vdr_minimal_with_vulns.json");
        let xml = format!("{artifacts}run_test_xml/bom_xml_vdr_simple.xml");

        let with_mark = |path: &str| {
            let file = NamedTempFile::new().unwrap();
            let content = [UTF8_BYTE_ORDER_MARK, &fs::read(path).unwrap()].concat();
            fs::write(file.path(), content).unwrap();
            file
        };

        assert_eq!(
            parse_vex_json(with_mark(&json).path()).unwrap(),
            parse_vex_json(&json).unwrap()
        );
        assert_eq!(
            parse_vex_xml(with_mark(&xml).path()).unwrap(),
            parse_vex_xml(&xml).unwrap()
        );
    }

    #[test]
    fn test_json_analysis_response_is_kept() {
        // The JSON key is `response`. cyclonedx-bom 0.8 looked for `responses`,
        // so response actions silently went missing from every report.
        let bom = parse_vex_json(format!(
            "{FIXTURES}/run_test/bom_vdr_with_complete_analysis.json"
        ))
        .expect("fixture must parse");

        assert_eq!(
            analysis_responses(&bom),
            responses(&[
                ("CVE-2023-12345", &["workaround_available"]),
                ("CVE-2024-98765", &["update", "workaround_available"]),
                ("CVE-2024-11111", &["update"]),
                ("CVE-2024-22222", &["update"]),
                ("CVE-2024-33333", &["will_not_fix"]),
                ("CVE-2024-44444", &["update", "rollback"]),
            ])
        );
    }

    #[test]
    fn test_spec_1_6_fixtures_are_read_natively() {
        for (format, bom) in parse_fixture_pair("spec_1_6_fields") {
            assert_eq!(bom.spec_version.to_string(), "1.6", "{format}");
            assert_eq!(
                component_names(&bom),
                ["libgamma", "AES-128-GCM"],
                "{format}"
            );
            assert_eq!(
                analysis_responses(&bom),
                responses(&[
                    ("CVE-2099-1601", &["update", "workaround_available"]),
                    ("CVE-2099-1602", &["will_not_fix"]),
                ]),
                "{format}"
            );

            // Fields added in 1.6 must be read, not skipped
            let library = component(&bom, 0);
            assert!(library.manufacturer.is_some(), "{format}");
            assert_eq!(
                library.omnibor_id.as_deref(),
                Some(&["gitoid:blob:sha1:261eeb9e9f8b2b4b0d119366dda99c6fd7d35c64".into()][..]),
                "{format}"
            );
            assert!(component(&bom, 1).crypto_properties.is_some(), "{format}");
        }
    }

    #[test]
    fn test_spec_1_7_fixtures_are_read_natively() {
        for (format, bom) in parse_fixture_pair("spec_1_7_fields") {
            assert_eq!(bom.spec_version.to_string(), "1.7", "{format}");
            assert_eq!(
                component_names(&bom),
                ["libdelta", "libepsilon"],
                "{format}"
            );
            assert_eq!(
                analysis_responses(&bom),
                responses(&[("CVE-2099-1701", &["update"]), ("CVE-2099-1702", &[])]),
                "{format}"
            );

            // Fields added in 1.7 must be read, not skipped
            let external = component(&bom, 1);
            assert_eq!(external.is_external, Some(true), "{format}");
            assert_eq!(
                external.version_range.as_deref(),
                Some("vers:generic/>=8.7.1|<9.0.0"),
                "{format}"
            );
        }
    }
}
