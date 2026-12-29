use std::fs;
use std::path::Path;
use std::process::Command;
use tempfile::TempDir;

mod common;

use common::paths;
use common::utils;

/// Helper function to run the vex2pdf command and verify success
fn run_vex2pdf(
    input_path: &str,
    output_dir: &Path,
    extra_args: Option<Vec<&str>>,
) -> std::process::Output {
    let output = Command::new(paths::PATH_TO_EXE)
        .arg("-d")
        .arg(output_dir)
        .args(extra_args.unwrap_or(vec![]))
        .arg(input_path)
        .output()
        .expect("Failed to execute command");

    let output = output;
    // Print stderr for debugging if not empty
    if !output.stderr.is_empty() {
        eprintln!("stderr: {}", utils::bytes_to_str(&output.stderr));
    }

    // Assert command succeeded
    assert!(
        output.status.success(),
        "Command failed with status: {}",
        output.status
    );

    // Assert success message
    utils::assert_output_contains(&output.stdout, "Successfully generated PDF:");

    output
}

/// Helper function to get the expected PDF filename from input path
fn get_expected_pdf_name(input_path: &str) -> String {
    let path = Path::new(input_path);
    let stem = path.file_stem().unwrap().to_str().unwrap();
    format!("{}.pdf", stem)
}

// ============================================================================
// JSON BOM Tests
// ============================================================================

#[test]
fn test_simple_bom_with_one_vuln() {
    let temp_dir = TempDir::new().expect("Failed to create temporary directory");

    run_vex2pdf(paths::SIMPLE_BOM_PATH, temp_dir.path(), None);

    let pdf_name = get_expected_pdf_name(paths::SIMPLE_BOM_PATH);
    let generated_pdf = temp_dir.path().join(&pdf_name);

    utils::assert_pdf_created(&generated_pdf);
    utils::assert_pdf_checksum_matches(&generated_pdf);
}

#[test]
fn test_vdr_minimal_with_vulns() {
    let temp_dir = TempDir::new().expect("Failed to create temporary directory");

    run_vex2pdf(paths::BOM_VDR_MINIMAL_WITH_VULNS, temp_dir.path(), None);

    let pdf_name = get_expected_pdf_name(paths::BOM_VDR_MINIMAL_WITH_VULNS);
    let generated_pdf = temp_dir.path().join(&pdf_name);

    utils::assert_pdf_created(&generated_pdf);
    utils::assert_pdf_checksum_matches(&generated_pdf);
}

#[test]
fn test_vdr_with_ghsa_entries() {
    let temp_dir = TempDir::new().expect("Failed to create temporary directory");

    run_vex2pdf(paths::BOM_VDR_WITH_GHSA_ENTRIES, temp_dir.path(), None);

    let pdf_name = get_expected_pdf_name(paths::BOM_VDR_WITH_GHSA_ENTRIES);
    let generated_pdf = temp_dir.path().join(&pdf_name);

    utils::assert_pdf_created(&generated_pdf);
    utils::assert_pdf_checksum_matches(&generated_pdf);
}

#[test]
fn test_vdr_with_many_vulns() {
    let temp_dir = TempDir::new().expect("Failed to create temporary directory");

    run_vex2pdf(paths::BOM_VDR_WITH_MANY_VULNS, temp_dir.path(), None);

    let pdf_name = get_expected_pdf_name(paths::BOM_VDR_WITH_MANY_VULNS);
    let generated_pdf = temp_dir.path().join(&pdf_name);

    utils::assert_pdf_created(&generated_pdf);
    utils::assert_pdf_checksum_matches(&generated_pdf);
}

#[test]
fn test_vdr_with_no_vulns() {
    let temp_dir = TempDir::new().expect("Failed to create temporary directory");

    run_vex2pdf(paths::BOM_VDR_WITH_NO_VULNS, temp_dir.path(), None);

    let pdf_name = get_expected_pdf_name(paths::BOM_VDR_WITH_NO_VULNS);
    let generated_pdf = temp_dir.path().join(&pdf_name);

    utils::assert_pdf_created(&generated_pdf);
    utils::assert_pdf_checksum_matches(&generated_pdf);
}

#[test]
fn test_vdr_with_links_as_versions() {
    let temp_dir = TempDir::new().expect("Failed to create temporary directory");

    run_vex2pdf(paths::BOM_VDR_WITH_LINKS_AS_VERSIONS, temp_dir.path(), None);

    let pdf_name = get_expected_pdf_name(paths::BOM_VDR_WITH_LINKS_AS_VERSIONS);
    let generated_pdf = temp_dir.path().join(&pdf_name);

    utils::assert_pdf_created(&generated_pdf);
    utils::assert_pdf_checksum_matches(&generated_pdf);
}

#[test]
fn test_vex_with_links_as_versions() {
    let temp_dir = TempDir::new().expect("Failed to create temporary directory");

    run_vex2pdf(paths::BOM_VEX_WITH_LINKS_AS_VERSIONS, temp_dir.path(), None);

    let pdf_name = get_expected_pdf_name(paths::BOM_VEX_WITH_LINKS_AS_VERSIONS);
    let generated_pdf = temp_dir.path().join(&pdf_name);

    utils::assert_pdf_created(&generated_pdf);
    utils::assert_pdf_checksum_matches(&generated_pdf);
}

#[test]
fn test_novulns_directory() {
    let temp_dir = TempDir::new().expect("Failed to create temporary directory");

    run_vex2pdf(paths::BOM_NOVULNS, temp_dir.path(), None);

    let pdf_name = get_expected_pdf_name(paths::BOM_NOVULNS);
    let generated_pdf = temp_dir.path().join(&pdf_name);

    utils::assert_pdf_created(&generated_pdf);
    utils::assert_pdf_checksum_matches(&generated_pdf);
}

// ============================================================================
// XML BOM Tests
// ============================================================================

#[test]
fn test_vdr_simple_xml() {
    let temp_dir = TempDir::new().expect("Failed to create temporary directory");

    run_vex2pdf(paths::BOM_VDR_SIMPLE_XML, temp_dir.path(), None);

    let pdf_name = get_expected_pdf_name(paths::BOM_VDR_SIMPLE_XML);
    let generated_pdf = temp_dir.path().join(&pdf_name);

    utils::assert_pdf_created(&generated_pdf);
    utils::assert_pdf_checksum_matches(&generated_pdf);
}

#[test]
fn test_vex_simple_xml() {
    let temp_dir = TempDir::new().expect("Failed to create temporary directory");

    run_vex2pdf(paths::BOM_VEX_SIMPLE_XML, temp_dir.path(), None);

    let pdf_name = get_expected_pdf_name(paths::BOM_VEX_SIMPLE_XML);
    let generated_pdf = temp_dir.path().join(&pdf_name);

    utils::assert_pdf_created(&generated_pdf);
    utils::assert_pdf_checksum_matches(&generated_pdf);
}

#[test]
fn test_sample_vex_xml() {
    let temp_dir = TempDir::new().expect("Failed to create temporary directory");

    run_vex2pdf(paths::SAMPLE_VEX_XML, temp_dir.path(), None);

    let pdf_name = get_expected_pdf_name(paths::SAMPLE_VEX_XML);
    let generated_pdf = temp_dir.path().join(&pdf_name);

    utils::assert_pdf_created(&generated_pdf);
    utils::assert_pdf_checksum_matches(&generated_pdf);
}

// ============================================================================
// Components Section Tests
// ============================================================================

/// The components section is shown by default, so every batch fixture already
/// gates the nested `(via ...)` rendering. What is not covered anywhere is the
/// opposite direction: `--show-components false` has to suppress the section.
#[test]
fn test_components_section_suppressed_when_show_components_is_off() {
    let temp_input_dir = TempDir::new().expect("Failed to create temp input dir");
    let temp_output_dir = TempDir::new().expect("Failed to create temp output dir");

    // the batch tests render this fixture with default settings, so this run needs
    // its own input name to get a checksum of its own
    let input_path = temp_input_dir
        .path()
        .join("bom_vdr_with_nested_components_nocomp.json");
    fs::copy(paths::BOM_VDR_WITH_NESTED_COMPONENTS, &input_path)
        .expect("Failed to copy nested components fixture");

    let _ = run_vex2pdf(
        input_path.to_str().expect("Invalid input path"),
        temp_output_dir.path(),
        Some(vec!["-c", "false"]),
    );

    let generated_pdf = temp_output_dir
        .path()
        .join("bom_vdr_with_nested_components_nocomp.pdf");

    utils::assert_pdf_created(&generated_pdf);
    utils::assert_pdf_checksum_matches(&generated_pdf);
}

// ============================================================================
// Report detail settings
// ============================================================================

/// Renders the rating variants with the given arguments and environment variables and compares
/// the result with the reference PDF `bom_vdr_with_rating_variants_<suffix>.pdf`.
///
/// The batch tests render this fixture with default settings, so every other setting needs an
/// input name, and thereby a checksum, of its own.
fn assert_rating_variants_match(suffix: &str, args: &[&str], envs: &[(&str, &str)]) {
    let temp_input_dir = TempDir::new().expect("Failed to create temp input dir");
    let temp_output_dir = TempDir::new().expect("Failed to create temp output dir");
    let name = format!("bom_vdr_with_rating_variants_{suffix}");

    let input_path = temp_input_dir.path().join(format!("{name}.json"));
    fs::copy(paths::BOM_VDR_WITH_RATING_VARIANTS, &input_path)
        .expect("Failed to copy rating variants fixture");

    let output = Command::new(paths::PATH_TO_EXE)
        .arg("-d")
        .arg(temp_output_dir.path())
        .args(args)
        .envs(envs.iter().copied())
        .arg(&input_path)
        .output()
        .expect("Failed to execute command");

    assert!(
        output.status.success(),
        "stderr: {}",
        utils::bytes_to_str(&output.stderr)
    );

    let generated_pdf = temp_output_dir.path().join(format!("{name}.pdf"));
    utils::assert_pdf_created(&generated_pdf);
    utils::assert_pdf_checksum_matches(&generated_pdf);
}

#[test]
fn test_scores_and_vectors_shown_via_cli() {
    assert_rating_variants_match(
        "cvss",
        &["--show-cvss-score", "true", "--show-cvss-vector", "true"],
        &[],
    );
}

#[test]
fn test_scores_and_vectors_shown_via_env() {
    assert_rating_variants_match(
        "cvss",
        &[],
        &[
            ("VEX2PDF_SHOW_CVSS_SCORE", "true"),
            ("VEX2PDF_SHOW_CVSS_VECTOR", "true"),
        ],
    );
}

#[test]
fn test_summary_without_metadata_via_cli() {
    assert_rating_variants_match(
        "summary",
        &["--show-summary", "true", "--show-metadata", "false"],
        &[],
    );
}

#[test]
fn test_summary_without_metadata_via_env() {
    assert_rating_variants_match(
        "summary",
        &[],
        &[
            ("VEX2PDF_SHOW_SUMMARY", "true"),
            ("VEX2PDF_SHOW_METADATA", "false"),
        ],
    );
}

// ============================================================================
// Batch Processing Tests
// ============================================================================

#[test]
fn test_batch_run_test_directory() {
    // Test batch processing of all files in run_test directory
    let temp_input_dir = TempDir::new().expect("Failed to create temp input dir");
    let temp_output_dir = TempDir::new().expect("Failed to create temp output dir");

    // Copy all test files from run_test directory
    let src_dir = Path::new(paths::SOURCE_BOMS_BASE_ARTIFACTS_DIR);
    let files_copied = utils::copy_directory_files(
        src_dir,
        temp_input_dir.path(),
        Some(vec!["_titles_override"]),
    )
    .expect("Failed to copy files");

    assert!(
        files_copied > 0,
        "No files were copied from run_test directory"
    );

    // Count expected processable files
    let expected_count = utils::count_processable_files(temp_input_dir.path());

    // Run vex2pdf on the directory
    let output = Command::new(paths::PATH_TO_EXE)
        .arg("-d")
        .arg(temp_output_dir.path())
        .arg(temp_input_dir.path())
        .output()
        .expect("Failed to execute command");

    assert!(
        output.status.success(),
        "Batch processing failed: {}",
        utils::bytes_to_str(&output.stderr)
    );

    // Verify correct number of PDFs created
    utils::assert_pdf_count(temp_output_dir.path(), expected_count);

    // Verify each PDF matches expected output
    for entry in std::fs::read_dir(temp_output_dir.path()).unwrap() {
        let entry = entry.unwrap();
        let generated_pdf = entry.path();
        if generated_pdf.extension().and_then(|e| e.to_str()) == Some("pdf") {
            utils::assert_pdf_checksum_matches(&generated_pdf);
        }
    }
}

#[test]
fn test_batch_run_test_xml_directory() {
    // Test batch processing of all files in run_test_xml directory
    let temp_input_dir = TempDir::new().expect("Failed to create temp input dir");
    let temp_output_dir = TempDir::new().expect("Failed to create temp output dir");

    // Copy all test files from run_test_xml directory
    let src_dir = Path::new(paths::SOURCE_BOMS_XML_ARTIFACTS_DIR);
    let files_copied = utils::copy_directory_files(
        src_dir,
        temp_input_dir.path(),
        Some(vec!["_titles_override"]),
    )
    .expect("Failed to copy files");

    assert!(
        files_copied > 0,
        "No files were copied from run_test_xml directory"
    );

    // Count expected processable files
    let expected_count = utils::count_processable_files(temp_input_dir.path());

    // Run vex2pdf on the directory
    let output = Command::new(paths::PATH_TO_EXE)
        .arg("-d")
        .arg(temp_output_dir.path())
        .arg(temp_input_dir.path())
        .output()
        .expect("Failed to execute command");

    assert!(
        output.status.success(),
        "Batch processing failed: {}",
        utils::bytes_to_str(&output.stderr)
    );

    // Verify correct number of PDFs created
    utils::assert_pdf_count(temp_output_dir.path(), expected_count);

    // Verify each PDF matches expected output
    for entry in std::fs::read_dir(temp_output_dir.path()).unwrap() {
        let entry = entry.unwrap();
        let generated_pdf = entry.path();
        if generated_pdf.extension().and_then(|e| e.to_str()) == Some("pdf") {
            utils::assert_pdf_checksum_matches(&generated_pdf);
        }
    }
}

#[test]
fn test_batch_no_args_current_directory() {
    // Test batch processing with no arguments (scans current directory)
    let temp_work_dir = TempDir::new().expect("Failed to create temp work dir");

    // Copy a few test files to the working directory
    std::fs::copy(
        paths::SIMPLE_BOM_PATH,
        temp_work_dir.path().join("test1.json"),
    )
    .expect("Failed to copy test file");

    std::fs::copy(
        paths::BOM_VDR_WITH_NO_VULNS,
        temp_work_dir.path().join("test2.json"),
    )
    .expect("Failed to copy test file");

    std::fs::copy(
        paths::BOM_VDR_SIMPLE_XML,
        temp_work_dir.path().join("test3.xml"),
    )
    .expect("Failed to copy test file");

    let expected_count = 3;

    // Run vex2pdf with NO arguments from that directory
    let output = Command::new(paths::PATH_TO_EXE)
        .current_dir(temp_work_dir.path())
        .output()
        .expect("Failed to execute command");

    assert!(
        output.status.success(),
        "Batch processing in current dir failed: {}",
        utils::bytes_to_str(&output.stderr)
    );

    // Verify PDFs were created in the same directory
    utils::assert_pdf_count(temp_work_dir.path(), expected_count);

    // Verify specific PDFs exist
    utils::assert_pdf_created(&temp_work_dir.path().join("test1.pdf"));
    utils::assert_pdf_created(&temp_work_dir.path().join("test2.pdf"));
    utils::assert_pdf_created(&temp_work_dir.path().join("test3.pdf"));
}

#[test]
fn test_batch_non_recursive_scanning() {
    // Test that directory scanning is non-recursive (only first level)
    let temp_input_dir = TempDir::new().expect("Failed to create temp input dir");
    let temp_output_dir = TempDir::new().expect("Failed to create temp output dir");

    // Create a subdirectory with a file
    let subdir = temp_input_dir.path().join("subdir");
    std::fs::create_dir(&subdir).expect("Failed to create subdir");

    std::fs::copy(paths::SIMPLE_BOM_PATH, subdir.join("nested.json"))
        .expect("Failed to copy to subdir");

    // Put files in the main directory
    std::fs::copy(
        paths::BOM_VDR_WITH_NO_VULNS,
        temp_input_dir.path().join("top_level1.json"),
    )
    .expect("Failed to copy to main dir");

    std::fs::copy(
        paths::BOM_VDR_SIMPLE_XML,
        temp_input_dir.path().join("top_level2.xml"),
    )
    .expect("Failed to copy to main dir");

    // Run vex2pdf on the directory
    let output = Command::new(paths::PATH_TO_EXE)
        .arg("-d")
        .arg(temp_output_dir.path())
        .arg(temp_input_dir.path())
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());

    // Only top-level files should be processed (2 files)
    utils::assert_pdf_count(temp_output_dir.path(), 2);

    // Verify top-level PDFs created
    utils::assert_pdf_created(&temp_output_dir.path().join("top_level1.pdf"));
    utils::assert_pdf_created(&temp_output_dir.path().join("top_level2.pdf"));

    // Nested file should NOT be processed
    assert!(
        !temp_output_dir.path().join("nested.pdf").exists(),
        "Should not process files in subdirectories"
    );
}

#[test]
fn test_batch_empty_directory() {
    // Test that running on empty directory handles gracefully
    let temp_empty_dir = TempDir::new().expect("Failed to create temp empty dir");
    let temp_output_dir = TempDir::new().expect("Failed to create temp output dir");

    let output = Command::new(paths::PATH_TO_EXE)
        .arg("-d")
        .arg(temp_output_dir.path())
        .arg(temp_empty_dir.path())
        .output()
        .expect("Failed to execute command");

    // Should succeed but process 0 files
    assert!(
        output.status.success(),
        "Empty directory processing should succeed"
    );

    // Verify no PDFs created
    utils::assert_pdf_count(temp_output_dir.path(), 0);

    let stdout = utils::bytes_to_str(&output.stdout);
    assert!(
        stdout.contains("Found 0 JSON files") || stdout.contains("Processed 0 files"),
        "Should report 0 files processed"
    );
}

// ============================================================================
// CLI Argument Tests
// ============================================================================

#[test]
fn test_output_directory_argument() {
    let temp_dir = TempDir::new().expect("Failed to create temporary directory");

    let output = Command::new(paths::PATH_TO_EXE)
        .arg("-d")
        .arg(temp_dir.path())
        .arg(paths::SIMPLE_BOM_PATH)
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());

    let pdf_name = get_expected_pdf_name(paths::SIMPLE_BOM_PATH);
    let generated_pdf = temp_dir.path().join(&pdf_name);

    utils::assert_pdf_created(&generated_pdf);
}

#[test]
fn test_invalid_output_directory_fails() {
    let output = Command::new(paths::PATH_TO_EXE)
        .arg("-d")
        .arg("/nonexistent/directory/that/does/not/exist")
        .arg(paths::SIMPLE_BOM_PATH)
        .output()
        .expect("Failed to execute command");

    // Command should fail
    assert!(!output.status.success());

    // Should have error message in stderr
    assert!(!output.stderr.is_empty());
}

#[test]
fn test_output_goes_to_the_current_directory_by_default() {
    // Without --output-dir, the PDF belongs in the directory the tool is run from,
    // even if the input file is somewhere else.
    let temp_dir = TempDir::new().expect("Failed to create temporary directory");

    let output = Command::new(paths::PATH_TO_EXE)
        .current_dir(temp_dir.path())
        .env_remove("VEX2PDF_OUTPUT_DIR")
        .arg(paths::SIMPLE_BOM_PATH)
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    utils::assert_pdf_count(temp_dir.path(), 1);
}

#[test]
fn test_startup_log_names_the_license_option() {
    // The log used to point to VEX2PDF_SHOW_OSS_LICENSES, long after the variable was removed.
    let temp_dir = TempDir::new().expect("Failed to create temporary directory");

    let output = Command::new(paths::PATH_TO_EXE)
        .arg("-d")
        .arg(temp_dir.path())
        .arg(paths::SIMPLE_BOM_PATH)
        .output()
        .expect("Failed to execute command");

    let stdout = utils::bytes_to_str(&output.stdout);
    assert!(
        stdout.contains("use --license to show Font license details"),
        "got: {stdout}"
    );
    assert!(!stdout.contains("VEX2PDF_SHOW_OSS_LICENSES"));
}

#[test]
fn test_invalid_bom_returns_nonzero_exit() {
    // A component without the required `name` breaks the spec in every version.
    // The tool must exit with a non-zero status so that calling scripts notice
    // the failure instead of silently succeeding.
    let temp_dir = TempDir::new().expect("Failed to create temporary directory");

    let output = Command::new(paths::PATH_TO_EXE)
        .arg("-d")
        .arg(temp_dir.path())
        .arg(paths::BOM_VDR_WITH_UNNAMED_COMPONENT)
        .output()
        .expect("Failed to execute command");

    assert!(
        !output.status.success(),
        "Expected non-zero exit on malformed BoM, got: {}\nstdout: {}\nstderr: {}",
        output.status,
        utils::bytes_to_str(&output.stdout),
        utils::bytes_to_str(&output.stderr),
    );

    let stderr = utils::bytes_to_str(&output.stderr);
    assert!(
        stderr.contains("missing field `name`"),
        "Expected per-file parse error in stderr, got: {stderr}"
    );
    assert!(
        stderr.contains("failed to process"),
        "Expected aggregate processing-failure message in stderr, got: {stderr}"
    );

    // No PDF should have been produced
    utils::assert_pdf_count(temp_dir.path(), 0);
}

#[test]
fn test_property_without_value_converts() {
    // `value` is optional in a property. OWASP Dependency-Track leaves it out
    // when the value is an empty string, so such files are common.
    let temp_dir = TempDir::new().expect("Failed to create temporary directory");

    let output = Command::new(paths::PATH_TO_EXE)
        .arg("-d")
        .arg(temp_dir.path())
        .arg(paths::BOM_VDR_WITH_PROPERTY_WITHOUT_VALUE)
        .output()
        .expect("Failed to execute command");

    assert!(
        output.status.success(),
        "Expected success, got: {}\nstderr: {}",
        output.status,
        utils::bytes_to_str(&output.stderr),
    );
    utils::assert_pdf_count(temp_dir.path(), 1);
}

#[test]
fn test_spec_1_6_is_not_downgraded() {
    for input in [
        paths::BOM_VDR_WITH_GHSA_ENTRIES,
        paths::BOM_VDR_WITH_GHSA_ENTRIES_XML,
    ] {
        let temp_dir = TempDir::new().expect("Failed to create temporary directory");

        let output = Command::new(paths::PATH_TO_EXE)
            .arg("-d")
            .arg(temp_dir.path())
            .arg(input)
            .output()
            .expect("Failed to execute command");

        assert!(output.status.success(), "{input} must convert");

        for stream in [&output.stdout, &output.stderr] {
            let text = utils::bytes_to_str(stream);
            assert!(
                !text.contains("Downgrading"),
                "{input} was downgraded: {text}"
            );
        }
    }
}

#[test]
fn test_nested_raw_value_payload_fails_cleanly() {
    // RUSTSEC-2026-0650: with serde_json's `raw_value` feature enabled, nested
    // `$serde_json::private::RawValue` objects bypass the recursion limit and
    // overflow the stack. The feature is off in the shipped binary but on in
    // test builds (see `[dev-dependencies]`), because any crate that depends on
    // vex2pdf can switch it on. The input must be rejected as a normal parse
    // error instead of killing the process.
    let mut nested = "1".to_string();
    for _ in 0..400 {
        let text = format!("{}{nested}{}", "[".repeat(120), "]".repeat(120))
            .replace('\\', "\\u005c")
            .replace('"', "\\u0022");
        nested = format!(r#"{{"$serde_json::private::RawValue":"{text}"}}"#);
    }
    let bom = format!(
        r#"{{"bomFormat":"CycloneDX","specVersion":"1.5","version":1,"payload":{nested}}}"#
    );

    let temp_dir = TempDir::new().expect("Failed to create temporary directory");
    let input = temp_dir.path().join("nested_raw_value.json");
    fs::write(&input, bom).expect("Failed to write payload");

    let output = Command::new(paths::PATH_TO_EXE)
        .arg("-d")
        .arg(temp_dir.path())
        .arg(&input)
        .output()
        .expect("Failed to execute command");

    // A stack overflow terminates the process abnormally, so the code is not 1
    assert_eq!(
        output.status.code(),
        Some(1),
        "Expected a clean failure, got: {}\nstderr: {}",
        output.status,
        utils::bytes_to_str(&output.stderr),
    );

    let stderr = utils::bytes_to_str(&output.stderr);
    assert!(
        stderr.contains("failed to process"),
        "Expected aggregate processing-failure message in stderr, got: {stderr}"
    );

    utils::assert_pdf_count(temp_dir.path(), 0);
}

#[test]
fn test_nonexistent_input_file_fails() {
    let temp_dir = TempDir::new().expect("Failed to create temporary directory");

    let output = Command::new(paths::PATH_TO_EXE)
        .arg("-d")
        .arg(temp_dir.path())
        .arg("/nonexistent/file.json")
        .output()
        .expect("Failed to execute command");

    // Command should fail
    assert!(!output.status.success());
}

#[test]
fn test_json_with_analysis_renders_correctly() {
    let temp_dir = TempDir::new().expect("Failed to create temporary directory");

    let _ = run_vex2pdf(paths::BOM_VDR_WITH_ANALYSIS, temp_dir.path(), None);

    // Verify PDF was created
    let pdf_name = get_expected_pdf_name(paths::BOM_VDR_WITH_ANALYSIS);
    let pdf_path = temp_dir.path().join(&pdf_name);
    assert!(
        pdf_path.exists(),
        "Expected PDF not found: {}",
        pdf_path.display()
    );

    // Verify PDF content with checksum
    utils::assert_pdf_checksum_matches(&pdf_path);
}

#[test]
fn test_xml_with_analysis_renders_correctly() {
    let temp_dir = TempDir::new().expect("Failed to create temporary directory");

    let _ = run_vex2pdf(paths::BOM_VDR_WITH_ANALYSIS_XML, temp_dir.path(), None);

    // Verify PDF was created
    let pdf_name = get_expected_pdf_name(paths::BOM_VDR_WITH_ANALYSIS_XML);
    let pdf_path = temp_dir.path().join(&pdf_name);
    assert!(
        pdf_path.exists(),
        "Expected PDF not found: {}",
        pdf_path.display()
    );

    // Verify PDF content with checksum
    utils::assert_pdf_checksum_matches(&pdf_path);
}

#[test]
fn test_err_output() {
    // trigger error path
    let output = Command::new(paths::PATH_TO_EXE)
        .arg("-d")
        .arg("/path/to/unknown")
        .output()
        .expect("failed to run executable");

    // verify error output
    let stderr_str = String::from_utf8_lossy(&output.stderr);
    assert!(stderr_str.contains("Problem setting up working environment"));
}

#[test]
fn test_license_output() {
    // trigger license output

    let output = Command::new(paths::PATH_TO_EXE)
        .arg("--license")
        .output()
        .expect("failed to run executable");

    // Verify content
    let stderr_str = String::from_utf8_lossy(&output.stdout);
    assert!(stderr_str.contains(
        "VEX2PDF is licensed under either MIT or Apache License, Version 2.0 at your option."
    ));
    assert!(stderr_str.contains("license text can be found under: https://gitlab.com/jurassicLizard/vex2pdf/-/blob/master/README.md#license"));
    assert!(stderr_str.contains("SIL OPEN FONT LICENSE Version 1.1 - 26 February 2007"));
    assert!(stderr_str.contains("DEALINGS IN THE FONT SOFTWARE"));
}

#[test]
fn test_version_long_output() {
    // Test --version flag output
    let output = Command::new(paths::PATH_TO_EXE)
        .arg("--version")
        .output()
        .expect("failed to run executable");

    // Verify version output contains copyright info
    let stdout_str = String::from_utf8_lossy(&output.stdout);
    assert!(stdout_str.contains("vex2pdf"));
    assert!(stdout_str.contains("CycloneDX (VEX) to PDF Converter"));
    assert!(stdout_str.contains("Copyright (c) 2025 Salem B. - MIT Or Apache 2.0 License"));
}

#[test]
fn test_version_info_on_startup() {
    // Test that version info appears in logs when software runs normally
    let temp_dir = TempDir::new().expect("Failed to create temp dir");

    let output = Command::new(paths::PATH_TO_EXE)
        .current_dir(temp_dir.path())
        .output()
        .expect("failed to run executable");

    // Verify version info appears in stdout logs
    let stdout_str = String::from_utf8_lossy(&output.stdout);
    assert!(stdout_str.contains("vex2pdf"));
    assert!(stdout_str.contains("CycloneDX (VEX) to PDF Converter"));
    assert!(stdout_str.contains("Copyright (c) 2025 Salem B. - MIT Or Apache 2.0 License"));
}

#[test]
fn test_report_title_override_via_cli() {
    let temp_dir = TempDir::new().expect("Failed to create temporary directory");

    let _ = run_vex2pdf(
        paths::BOM_VDR_WITH_MANY_VULNS_TITLES_OVERRIDE,
        temp_dir.path(),
        Some(vec!["-t", "Title override", "-n", "Meta name override"]),
    );

    // Verify PDF was created
    let pdf_name = get_expected_pdf_name(paths::BOM_VDR_WITH_MANY_VULNS_TITLES_OVERRIDE);
    let pdf_path = temp_dir.path().join(&pdf_name);
    assert!(
        pdf_path.exists(),
        "Expected PDF not found: {}",
        pdf_path.display()
    );

    // Verify PDF content with checksum
    utils::assert_pdf_checksum_matches(&pdf_path);
}
