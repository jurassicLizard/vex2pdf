//! PDF generation functionality for CycloneDX (VEX) reports.
//!
//! This module handles the conversion from CycloneDX (VEX) data structures to
//! formatted PDF documents using the genpdf library.
//!
//! The generator supports various VEX elements, including vulnerabilities,
//! components, and document metadata.
//!

use crate::lib_utils::config::Config;
use crate::pdf::font_config::FontsDir;
use cyclonedx_bom::models::component::{Component, Components};
use cyclonedx_bom::models::tool::Tools;
use cyclonedx_bom::models::vulnerability::{Vulnerabilities, Vulnerability};
use cyclonedx_bom::models::vulnerability_analysis::{ImpactAnalysisResponse, ImpactAnalysisState};
use cyclonedx_bom::models::vulnerability_rating::{
    ScoreMethod, Severity, VulnerabilityRating, VulnerabilityRatings,
};
use cyclonedx_bom::prelude::Bom;
use genpdf::elements::Paragraph;
use genpdf::style::{Color, Style, StyledString};
use genpdf::{Alignment, Document, Element};
use std::collections::HashMap;
use std::io;
use std::path::Path;
use std::sync::Arc;

// begin macro utilities
macro_rules! create_versioned_comp_styled {
    ($comp_name:expr,$version_option:expr,$comp_style:expr,$version_style:expr) => {{
        let mut meta_tool_para =
            Paragraph::default().styled_string($comp_name.to_string(), $comp_style);

        if let Some(tool_ver) = &$version_option {
            let tool_ver_str = StyledString::new(format!(" ({tool_ver})"), $version_style);
            meta_tool_para.push(tool_ver_str);
        }
        meta_tool_para
    }};
}
// end macro utilities
/// Utilities used by the generator
pub(super) struct Utils;
impl Utils {
    /// This is used for analysis results to prettify labels like 'not_justified' into "Not Justified"
    /// as an example. This applies to everything containing an underscore in it
    pub(super) fn prettify_string_analysis(state_str: &str) -> String {
        let ret: Vec<String> = state_str
            .split('_')
            .map(|e| {
                if !e.is_empty() {
                    format!("{}{}", e[0..1].to_uppercase(), &e[1..])
                } else {
                    String::new()
                }
            })
            .collect();

        ret.join(" ").to_string()
    }

    /// Returns a styled format for impact analysis response actions.
    ///
    /// Color scheme:
    /// - Update/Rollback: Blue (action available)
    /// - Workaround: Orange (temporary solution)
    /// - Can't/Won't Fix: Red (no fix)
    pub(super) fn get_style_analysis_response(response: &ImpactAnalysisResponse) -> Style {
        match response {
            ImpactAnalysisResponse::Update => {
                Style::new()
                    .with_font_size(10)
                    .with_color(Color::Rgb(0, 102, 204)) // Blue - action available
            }
            ImpactAnalysisResponse::Rollback => {
                Style::new()
                    .with_font_size(10)
                    .with_color(Color::Rgb(0, 102, 204)) // Blue - action available
            }
            ImpactAnalysisResponse::WorkaroundAvailable => {
                Style::new()
                    .with_font_size(10)
                    .with_color(Color::Rgb(255, 140, 0)) // Orange - temporary solution
            }
            ImpactAnalysisResponse::CanNotFix => {
                Style::new()
                    .with_font_size(10)
                    .with_color(Color::Rgb(178, 34, 34)) // Red - no fix possible
            }
            ImpactAnalysisResponse::WillNotFix => {
                Style::new()
                    .with_font_size(10)
                    .with_color(Color::Rgb(178, 34, 34)) // Red - no fix planned
            }
            ImpactAnalysisResponse::UndefinedResponse(_) => {
                Style::new()
                    .with_font_size(10)
                    .with_color(Color::Rgb(128, 128, 128)) // Gray - undefined
            }
        }
    }

    pub(super) fn get_style_analysis_state(state: &ImpactAnalysisState) -> Style {
        match state {
            ImpactAnalysisState::Resolved => {
                Style::new()
                    .with_font_size(10)
                    .with_color(Color::Rgb(0, 128, 0)) // Green - safe/resolved
                    .bold()
            }
            ImpactAnalysisState::ResolvedWithPedigree => {
                Style::new()
                    .with_font_size(10)
                    .with_color(Color::Rgb(0, 100, 0)) // Dark green - verified safe
                    .bold()
            }
            ImpactAnalysisState::Exploitable => {
                Style::new()
                    .with_font_size(10)
                    .with_color(Color::Rgb(178, 34, 34)) // Firebrick red - critical attention
                    .bold()
            }
            ImpactAnalysisState::InTriage => {
                Style::new()
                    .with_font_size(10)
                    .with_color(Color::Rgb(255, 140, 0)) // Dark orange - warning/investigation
                    .bold()
            }
            ImpactAnalysisState::FalsePositive => {
                Style::new()
                    .with_font_size(10)
                    .with_color(Color::Rgb(70, 130, 180)) // Steel blue - informational
                    .bold()
            }
            ImpactAnalysisState::NotAffected => {
                Style::new()
                    .with_font_size(10)
                    .with_color(Color::Rgb(34, 139, 34)) // Forest green - safe/not applicable
                    .bold()
            }
            ImpactAnalysisState::UndefinedImpactAnalysisState(_) => {
                Style::new()
                    .with_font_size(10)
                    .with_color(Color::Rgb(128, 128, 128)) // Gray - undefined/unknown
                    .bold()
            }
        }
    }

    /// returns a formatted text in the form > **key**: value < where value can be a long text
    /// also converts any newline character in val to real newlines for proper rendering
    pub(super) fn get_formatted_key_val_text(key: &str, val: &str, style: Style) -> Paragraph {
        let mut lines = val.split('\n');
        let first_line = lines.next().unwrap_or_default().trim(); // it is safe to unwrap here as we mapped the reference to return None when empty thus moving into the else branch and not here
        let mut res = Paragraph::default()
            .styled_string(format!("{key}: "), style.bold())
            .styled_string(first_line, style);

        for line in lines {
            res.push_styled(line, style);
        }

        res
    }

    /// Formats a vector of styled strings as a bracketed, comma-separated paragraph.
    ///
    /// Creates a paragraph in the format `[ item1, item2, item3 ]` where each item
    /// retains its individual styling while brackets and commas use the provided style.
    ///
    /// # Arguments
    /// * `multi_style_scentence` - Vector of `StyledString` items to format
    /// * `style` - Style for brackets `[ ]` and comma separators `, `
    ///
    /// # Returns
    /// A [`Paragraph`] with the formatted content. Returns a paragraph object representing `[ ]` if the vector is empty.
    ///
    pub(super) fn get_styled_vector_as_paragraph(
        key: Option<impl ToString>,
        multi_style_scentence: Vec<StyledString>,
        style: Style,
    ) -> Paragraph {
        let mut scentence_iter = multi_style_scentence.into_iter();

        let mut styled_vector_par = Paragraph::default();
        if let Some(key_val) = key {
            styled_vector_par.push_styled(format!("{}: ", key_val.to_string()), style.bold());
        }

        styled_vector_par.push_styled("[ ", style.bold());

        styled_vector_par.push(scentence_iter.next().unwrap_or_default());

        for scentence_part in scentence_iter {
            styled_vector_par.push_styled(", ", style);
            styled_vector_par.push(scentence_part);
        }

        styled_vector_par.push_styled(" ]", style.bold());

        styled_vector_par
    }

    /// Walks a component tree depth-first and returns every component in document
    /// order, parent before its children, together with the chain of assemblies it
    /// is nested inside (outermost first, empty for a top-level component).
    ///
    /// CycloneDX allows a component to contain components
    /// (`component.components`), which is a hierarchical assembly rather than a
    /// dependency tree. Since bom-refs are document-wide, a vulnerability may
    /// target a component at any depth, so the whole tree has to be walked.
    fn flatten_components<'b>(
        components: &'b Components,
    ) -> Vec<(&'b Component, Vec<Ancestor<'b>>)> {
        let mut flattened = Vec::with_capacity(components.0.len());
        Self::flatten_components_into(components, &mut Vec::new(), &mut flattened);
        flattened
    }

    /// Recursion step of [`Utils::flatten_components`], carrying the current
    /// ancestor path down the tree.
    fn flatten_components_into<'b>(
        components: &'b Components,
        ancestors: &mut Vec<Ancestor<'b>>,
        flattened: &mut Vec<(&'b Component, Vec<Ancestor<'b>>)>,
    ) {
        for component in &components.0 {
            flattened.push((component, ancestors.clone()));

            if let Some(nested) = &component.components {
                ancestors.push(Ancestor {
                    name: &component.name,
                    version: Self::version_or_range(component),
                });
                Self::flatten_components_into(nested, ancestors, flattened);
                ancestors.pop();
            }
        }
    }

    /// The version of a component. External components may declare a range instead, from
    /// CycloneDX 1.7 on.
    fn version_or_range(component: &Component) -> Option<&str> {
        component
            .version
            .as_deref()
            .or(component.version_range.as_deref())
    }

    /// Splits a version into parts that may be wrapped onto separate lines, after each `|`.
    ///
    /// Version ranges use it as separator and contain no spaces, and genpdf silently drops a
    /// word that is wider than the line. A plain version stays in one part.
    fn version_parts(version: &str, style: Style) -> Vec<StyledString> {
        version
            .split_inclusive('|')
            .map(|part| StyledString::new(part, style))
            .collect()
    }

    /// Indexes every component of the tree by its bom-ref so that affected
    /// references can be resolved at any nesting depth.
    ///
    /// Components without a bom-ref cannot be referenced and are therefore not
    /// indexed, but they still appear as ancestors of their children. On a
    /// duplicate bom-ref the later component wins.
    fn index_components<'b>(components: &'b Components) -> HashMap<&'b str, IndexedComponent<'b>> {
        let flattened = Self::flatten_components(components);
        let mut index = HashMap::with_capacity(flattened.len());

        for (component, ancestors) in flattened {
            if let Some(ref_id) = &component.bom_ref {
                index.insert(
                    ref_id.as_str(),
                    IndexedComponent {
                        name: &component.name,
                        version: Self::version_or_range(component).unwrap_or("undefined"),
                        ancestors,
                    },
                );
            }
        }

        index
    }

    /// Builds the `(via ...)` marker naming the assemblies a nested component sits
    /// in, outermost first. Returns no fragments at all for a top-level component,
    /// which is what keeps documents without nesting rendering unchanged.
    ///
    /// An ancestor without a version is rendered as its name alone.
    fn via_suffix_parts(
        ancestors: &[Ancestor],
        name_style: Style,
        version_style: Style,
        glue_style: Style,
    ) -> Vec<StyledString> {
        if ancestors.is_empty() {
            return Vec::new();
        }

        let mut parts = Vec::with_capacity(ancestors.len() * 3 + 2);
        parts.push(StyledString::new(" (via ", glue_style));

        for (i, ancestor) in ancestors.iter().enumerate() {
            if i > 0 {
                parts.push(StyledString::new(" > ", glue_style));
            }

            parts.push(StyledString::new(ancestor.name, name_style));

            if let Some(version) = ancestor.version {
                parts.extend(Self::version_parts(&format!(": {version}"), version_style));
            }
        }

        parts.push(StyledString::new(")", glue_style));

        parts
    }

    /// Builds the label of a component: its name, optionally followed by
    /// `: version`, then the `(via ...)` ancestry marker.
    ///
    /// This is the single place the wording is defined, so the affected-components
    /// line and the components section cannot drift apart.
    fn component_label_parts(
        name: &str,
        version: Option<&str>,
        ancestors: &[Ancestor],
        name_style: Style,
        version_style: Style,
        glue_style: Style,
    ) -> Vec<StyledString> {
        let mut parts = vec![StyledString::new(name, name_style)];

        if let Some(version) = version {
            parts.extend(Self::version_parts(&format!(": {version}"), version_style));
        }

        parts.extend(Self::via_suffix_parts(
            ancestors,
            name_style,
            version_style,
            glue_style,
        ));

        parts
    }

    /// Recognises the scoring method from the vector, for ratings that do not name it.
    ///
    /// OWASP Dependency-Track 5 leaves the method out of its CVSS v4 ratings. CVSS states its
    /// version at the start of the vector from 3.0 on. A CVSS v2 vector has no such prefix, but
    /// it is the only version with the `Au` (authentication) metric.
    fn method_from_vector(vector: &str) -> Option<ScoreMethod> {
        let vector = vector.trim().trim_start_matches('(').trim_end_matches(')');

        if vector.starts_with("CVSS:4.0/") {
            Some(ScoreMethod::CVSSv4)
        } else if vector.starts_with("CVSS:3.1/") {
            Some(ScoreMethod::CVSSv31)
        } else if vector.starts_with("CVSS:3.0/") {
            Some(ScoreMethod::CVSSv3)
        } else if vector.starts_with("AV:") && vector.contains("/Au:") {
            Some(ScoreMethod::CVSSv2)
        } else {
            None
        }
    }

    /// Splits a vector into pieces that may be wrapped onto separate lines, after each slash.
    ///
    /// genpdf only wraps between words and silently drops a word that is wider than the line. A
    /// piece without slashes is therefore cut at a length that fits on any line.
    fn vector_pieces(vector: &str) -> Vec<String> {
        const MAX_PIECE_LEN: usize = 40;

        vector
            .split_inclusive('/')
            .flat_map(|metric| {
                let chars: Vec<char> = metric.chars().collect();
                chars
                    .chunks(MAX_PIECE_LEN)
                    .map(|chunk| chunk.iter().collect())
                    .collect::<Vec<String>>()
            })
            .collect()
    }

    /// The highest severity any rating of the vulnerability states, `Unknown` if there is none.
    fn highest_severity(vuln: &Vulnerability) -> SeverityLevel {
        vuln.vulnerability_ratings
            .iter()
            .flat_map(|ratings| &ratings.0)
            .filter_map(|rating| rating.severity.as_ref())
            .map(SeverityLevel::from)
            .max()
            .unwrap_or(SeverityLevel::Unknown)
    }

    /// Counts each vulnerability once, under its highest severity. The result starts with the
    /// most severe level and contains every level, also those with a count of zero.
    fn count_by_severity(vulnerabilities: &Vulnerabilities) -> Vec<(SeverityLevel, usize)> {
        let levels: Vec<SeverityLevel> = vulnerabilities
            .0
            .iter()
            .map(Self::highest_severity)
            .collect();

        SeverityLevel::ALL
            .iter()
            .map(|level| (*level, levels.iter().filter(|l| *l == level).count()))
            .collect()
    }

    /// Counts the vulnerabilities whose analysis says that nothing is left to do: not affected,
    /// false positive or resolved.
    fn count_settled(vulnerabilities: &Vulnerabilities) -> usize {
        vulnerabilities
            .0
            .iter()
            .filter_map(|vuln| vuln.vulnerability_analysis.as_ref()?.state.as_ref())
            .filter(|state| {
                matches!(
                    state,
                    ImpactAnalysisState::NotAffected
                        | ImpactAnalysisState::FalsePositive
                        | ImpactAnalysisState::Resolved
                        | ImpactAnalysisState::ResolvedWithPedigree
                )
            })
            .count()
    }
}

/// Severity of a vulnerability in the executive summary, ordered from least to most severe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum SeverityLevel {
    Unknown,
    None,
    Info,
    Low,
    Medium,
    High,
    Critical,
}

impl SeverityLevel {
    /// All levels in the order they are displayed
    const ALL: [Self; 7] = [
        Self::Critical,
        Self::High,
        Self::Medium,
        Self::Low,
        Self::Info,
        Self::None,
        Self::Unknown,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Critical => "Critical",
            Self::High => "High",
            Self::Medium => "Medium",
            Self::Low => "Low",
            Self::Info => "Info",
            Self::None => "None",
            Self::Unknown => "Unknown",
        }
    }

    fn color(self) -> Color {
        match self {
            Self::Critical => Color::Rgb(139, 0, 0), // Dark red
            Self::High => Color::Rgb(178, 34, 34),   // Firebrick red
            Self::Medium => Color::Rgb(255, 140, 0), // Dark orange
            Self::Low => Color::Rgb(70, 130, 180),   // Steel blue
            Self::Info | Self::None | Self::Unknown => Color::Rgb(128, 128, 128), // Gray
        }
    }

    /// `Info` and `None` are rare, so they only get a column if there is something to count
    fn hidden_when_zero(self) -> bool {
        matches!(self, Self::Info | Self::None)
    }
}

impl From<&Severity> for SeverityLevel {
    fn from(severity: &Severity) -> Self {
        match severity {
            Severity::Critical => Self::Critical,
            Severity::High => Self::High,
            Severity::Medium => Self::Medium,
            Severity::Low => Self::Low,
            Severity::Info => Self::Info,
            Severity::None => Self::None,
            Severity::Unknown | Severity::UndefinedSeverity(_) => Self::Unknown,
        }
    }
}

/// One assembly a nested component is contained in.
///
/// `version` is `None` when the assembly carries no version, in which case the
/// `(via ...)` marker shows its name alone.
#[derive(Debug, Clone, PartialEq)]
struct Ancestor<'b> {
    name: &'b str,
    version: Option<&'b str>,
}

/// A component of the document, resolvable by its bom-ref, together with the
/// assemblies it is nested inside (outermost first, empty for a top-level
/// component).
#[derive(Debug, Clone, PartialEq)]
struct IndexedComponent<'b> {
    name: &'b str,
    version: &'b str,
    ancestors: Vec<Ancestor<'b>>,
}
pub struct PdfGenerator {
    title_style: Style,
    header_style: Style,
    normal_style: Style,
    indent_style: Style,
    comp_name_style: Style,
    version_style: Style,
    cve_id_style: Style,
    cve_published_style: Style,
    /// This is the full configuration passed to the generator, including the `show_components`, `show_novulns_msg` and more
    /// this replaces the old behaviour of individually listing the properties as members of this struct
    /// this is an Arc for cases where the pdfgenerator is used by multiple threads to avoid copying
    /// around the entire configuration on every thread's stack
    config: Arc<Config>,
}

impl Default for PdfGenerator {
    /// Creates a new PDF generator with default report and PDF titles.
    ///
    /// This implementation of the `Default` trait provides a convenient way to create a
    /// `PdfGenerator` with standard titles suitable for vulnerability reports.
    ///
    /// # Returns
    ///
    /// A new `PdfGenerator` instance with:
    /// - Report title: "Vulnerability Report Document"
    /// - PDF title: "VEX Vulnerability Report"
    /// - Default styling for all text elements
    ///
    /// # Examples
    ///
    /// ```rust
    /// use vex2pdf::pdf::generator::PdfGenerator;
    /// use std::default::Default;
    ///
    /// // Create a generator with default settings
    /// let generator = PdfGenerator::default();
    ///
    /// // Alternatively
    /// let generator: PdfGenerator = Default::default();
    /// ```
    fn default() -> Self {
        Self::new(Arc::new(Config::default()))
    }
}

impl<'b> PdfGenerator {
    ///
    /// # Arguments
    ///
    /// * `report_title` - The title displayed as the main heading on the first page of the report
    /// * `pdf_title` - The title displayed in the PDF reader window/tab when the document is opened
    /// * `show_novulns_msg` - Whether the `No Vulnerabilities reported` message is shown when no vulnerabilities are available
    /// * `show_components` - Whether the `components section` is shown
    ///
    /// # Returns
    ///
    /// A new `PdfGenerator` instance with default styles and the specified titles
    ///
    /// # Examples
    ///
    /// ```rust
    /// use std::sync::Arc;
    /// use vex2pdf::lib_utils::config::Config;
    /// use vex2pdf::pdf::generator::PdfGenerator;
    ///
    /// //  *Warning* : While this is a valid use of the software config Default implementation
    /// //  it should be noted that default reads environment settings like the working directory and
    /// //  thus may not fit your needs.
    ///
    /// //  Create a generator with custom titles showing a No Vulnerabilities message if
    /// // the vulnerabilities array is empty and hiding the components sections
    /// let config = Config::default()
    ///     .show_novulns_msg(true)
    ///     .show_components(false)
    ///     .report_title("Custom title")
    ///     .pdf_meta_name("Custom meta name");
    /// let generator = PdfGenerator::new(Arc::new(config));
    /// ```
    pub fn new(config: Arc<Config>) -> Self {
        // Initialize with default styles
        let title_style = Style::new()
            .with_font_size(18)
            .with_color(Color::Rgb(0, 0, 80));

        let header_style = Style::new()
            .with_font_size(14)
            .with_color(Color::Rgb(0, 0, 80));

        let normal_style = Style::new().with_font_size(11);

        let indent_style = Style::new()
            .with_font_size(10)
            .with_color(Color::Rgb(40, 40, 40));

        let comp_name_style = Style::new()
            .with_font_size(10)
            .with_color(Color::Rgb(0, 51, 102))
            .italic();

        let version_style = Style::new()
            .with_font_size(10)
            .with_color(Color::Rgb(128, 128, 128));
        let cve_published_style = version_style.with_font_size(6).italic();

        let cve_id_style = Style::new()
            .with_font_size(11)
            .with_color(Color::Rgb(139, 0, 0))
            .bold();
        Self {
            title_style,
            header_style,
            normal_style,
            indent_style,
            comp_name_style,
            version_style,
            cve_id_style,
            cve_published_style,
            config,
        }
    }

    /// Gets the default title for the pdf metadata
    fn get_default_pdf_meta_name() -> &'static str {
        "Vulnerability Report"
    }

    /// Gets the default title for pure BoM reports with no vulnerabilities' section
    fn get_default_pdf_meta_name_bom() -> &'static str {
        "Bill of Materials"
    }

    /// Gets the default title of the report which shows on the first page
    fn get_default_report_title() -> &'static str {
        "Vulnerability Report Document"
    }

    /// Gets the default title of the report which shows on the first page for pure BoM reports
    /// with no vulnerabilies' section
    fn get_default_report_title_bom() -> &'static str {
        "Bill of Materials Document"
    }

    /// Generates a PDF report from a CycloneDX VEX document.
    ///
    /// # Arguments
    ///
    /// * `vex` - The CycloneDX VEX document to convert
    /// * `output_path` - Path where the PDF report will be saved
    ///
    /// # Returns
    ///
    /// Result indicating success or an error with details
    pub fn generate_pdf<P: AsRef<Path>>(
        &self,
        vex: &'b Bom,
        output_path: P,
    ) -> Result<(), io::Error> {
        // Index the component list if available, this is later used to resolve the
        // affected components of a vulnerability. Nested components are indexed as
        // well, as a vulnerability may target a component at any depth of a
        // component assembly.
        let comp_ref_map = match &vex.components {
            Some(components) => Utils::index_components(components),
            None => HashMap::<&'b str, IndexedComponent>::new(),
        };
        let mut doc = Document::new(FontsDir::build().font_family);
        // Set up the document with default fonts

        let document_title = self.get_report_title();
        let pdf_title = self.get_doc_meta_name();

        doc.set_title(pdf_title);
        let mut decorator = genpdf::SimplePageDecorator::new();
        decorator.set_margins(10);
        let header_title = document_title.to_string();
        decorator.set_header(move |page| {
            let mut layout = genpdf::elements::LinearLayout::vertical();
            if page > 1 {
                layout.push(Paragraph::new(&header_title).aligned(Alignment::Left));

                layout.push(Paragraph::new(format!("Page {page}")).aligned(Alignment::Center));
                layout.push(genpdf::elements::Break::new(2));
            }
            layout.styled(
                Style::new()
                    .with_font_size(10)
                    .with_color(Color::Rgb(0, 0, 80)),
            )
        });

        doc.set_page_decorator(decorator);

        // Add title and basic information
        doc.push(Paragraph::default().styled_string(document_title, self.title_style));
        doc.push(genpdf::elements::Break::new(1.0));

        // Add metadata if available. The date and the component are always shown, the
        // technical details only if the user wants them.
        let show_metadata = self.config.show_metadata;
        let document_info = vex.metadata.as_ref().filter(|metadata| {
            show_metadata || metadata.timestamp.is_some() || metadata.component.is_some()
        });

        if let Some(metadata) = document_info {
            doc.push(Paragraph::default().styled_string("Document Information", self.header_style));
            doc.push(genpdf::elements::Break::new(1));

            // Add timestamp if available
            if let Some(timestamp) = &metadata.timestamp {
                doc.push(
                    Paragraph::default()
                        .styled_string(format!("Date: {timestamp}"), self.normal_style.italic()),
                );
            }

            doc.push(genpdf::elements::Break::new(1));

            // Add tools information if available
            if let Some(tools) = metadata.tools.as_ref().filter(|_| show_metadata) {
                doc.push(Paragraph::default().styled_string("Tools:", self.normal_style.bold()));

                let mut ul_tools = genpdf::elements::UnorderedList::new();

                match tools {
                    Tools::List(tools_list) => {
                        for tool in tools_list {
                            if let Some(tool_name) = &tool.name {
                                let meta_tool_para = create_versioned_comp_styled!(
                                    tool_name,
                                    &tool.version,
                                    self.indent_style,
                                    self.version_style
                                );
                                ul_tools.push(meta_tool_para);
                            }
                        }
                    }
                    Tools::Object {
                        services: services_obj,
                        components: components_obj,
                    } => {
                        // Handle components used as tools
                        if let Some(components) = &components_obj {
                            for component in &components.0 {
                                let styled_comp = create_versioned_comp_styled!(
                                    &component.name,
                                    &component.version,
                                    self.indent_style,
                                    self.version_style
                                );
                                ul_tools.push(styled_comp);
                            }
                        }

                        // Handle services used as tools
                        if let Some(services) = &services_obj {
                            for service in &services.0 {
                                let styled_service = create_versioned_comp_styled!(
                                    &service.name,
                                    &service.version,
                                    self.indent_style,
                                    self.version_style
                                );
                                ul_tools.push(styled_service);
                            }
                        }
                    }
                }

                doc.push(ul_tools);
                doc.push(genpdf::elements::Break::new(1));
            }

            if let Some(component) = &metadata.component {
                let mut comp_para = Paragraph::default()
                    .styled_string("Component name : ", self.normal_style.bold())
                    .styled_string(component.name.to_string(), self.indent_style);

                if let Some(comp_vers) = &component.version {
                    let ver_str = StyledString::new(format!(" ({comp_vers})"), self.version_style);
                    comp_para.push(ver_str);
                }

                doc.push(comp_para);
            }

            doc.push(genpdf::elements::Break::new(1.0));
        }

        // Add basic BOM information
        if show_metadata {
            doc.push(
                Paragraph::default()
                    .styled_string("BOM Format: ", self.normal_style.bold())
                    .styled_string("CycloneDX", self.normal_style),
            );
            doc.push(
                Paragraph::default()
                    .styled_string("Specification Version: ", self.normal_style.bold())
                    .styled_string(format!("{}", vex.spec_version), self.normal_style),
            );

            doc.push(
                Paragraph::default()
                    .styled_string("Version: ", self.normal_style.bold())
                    .styled_string(format!("{}", vex.version), self.normal_style),
            );

            if let Some(serial) = &vex.serial_number {
                doc.push(
                    Paragraph::default()
                        .styled_string("Serial Number: ", self.normal_style.bold())
                        .styled_string(format!("{serial}"), self.normal_style),
                );
            }
        }

        doc.push(genpdf::elements::Break::new(if show_metadata {
            2.0
        } else {
            1.0
        }));

        // Add a Vulnerabilities section or a components list or both depending on user options

        if !self.config.pure_bom_novulns {
            if self.config.show_summary {
                doc = self.render_summary(doc, vex);
            }

            doc = self.render_vulns(doc, vex, &comp_ref_map);
        }

        if self.config.pure_bom_novulns || self.config.show_components {
            doc = self.render_components(doc, vex);
        }

        // Render the document
        doc.render_to_file(output_path)
            .expect("failed to write file");

        Ok(())
    }

    /// report title helper
    fn get_report_title(&self) -> &str {
        if let Some(title) = self.config.report_title.as_ref() {
            title
        } else if self.config.pure_bom_novulns {
            Self::get_default_report_title_bom()
        } else {
            Self::get_default_report_title()
        }
    }

    /// Document meta name helper
    fn get_doc_meta_name(&self) -> &str {
        if let Some(meta_name) = self.config.pdf_meta_name.as_ref() {
            meta_name
        } else if self.config.pure_bom_novulns {
            Self::get_default_pdf_meta_name_bom()
        } else {
            Self::get_default_pdf_meta_name()
        }
    }

    /// Renders the executive summary, which counts the vulnerabilities by severity. Documents
    /// without vulnerabilities have no summary.
    fn render_summary(&self, mut doc: Document, vex: &Bom) -> Document {
        let Some(vulnerabilities) = vex.vulnerabilities.as_ref().filter(|v| !v.0.is_empty()) else {
            return doc;
        };

        let mut columns: Vec<(&str, usize, Color)> = Utils::count_by_severity(vulnerabilities)
            .into_iter()
            .filter(|(level, count)| *count > 0 || !level.hidden_when_zero())
            .map(|(level, count)| (level.label(), count, level.color()))
            .collect();
        columns.push(("Total", vulnerabilities.0.len(), Color::Rgb(0, 0, 80)));

        let label_style = self.indent_style.bold();
        let count_style = Style::new().with_font_size(14).bold();
        let zero_style = Style::new()
            .with_font_size(14)
            .with_color(Color::Rgb(170, 170, 170));

        let cell = |text: String, style: Style| -> Box<dyn Element> {
            Box::new(
                Paragraph::default()
                    .styled_string(text, style)
                    .aligned(Alignment::Center)
                    .padded(genpdf::Margins::trbl(0.5, 0, 1.5, 0)),
            )
        };

        let mut table = genpdf::elements::TableLayout::new(vec![1; columns.len()]);
        table.set_cell_decorator(genpdf::elements::FrameCellDecorator::new(true, true, false));

        let labels = columns
            .iter()
            .map(|(label, _, _)| cell(label.to_string(), label_style))
            .collect();
        let counts = columns
            .iter()
            .map(|(_, count, color)| {
                let style = if *count == 0 {
                    zero_style
                } else {
                    count_style.with_color(*color)
                };
                cell(count.to_string(), style)
            })
            .collect();

        for row in [labels, counts] {
            table
                .push_row(row)
                .expect("every row has one cell per column");
        }

        doc.push(Paragraph::default().styled_string("Executive Summary", self.header_style));
        doc.push(genpdf::elements::Break::new(1.0));
        doc.push(table);

        // without this line, a report full of settled findings looks like a list of open problems
        let settled = Utils::count_settled(vulnerabilities);
        if settled > 0 {
            doc.push(genpdf::elements::Break::new(0.5));
            doc.push(Paragraph::default().styled_string(
                format!(
                    "{settled} of {} are assessed as not affected, false positive or resolved.",
                    vulnerabilities.0.len()
                ),
                self.indent_style,
            ));
        }

        doc.push(genpdf::elements::Break::new(2.0));

        doc
    }

    /// Builds the bullet list with the ratings of a vulnerability.
    fn ratings_list(
        &self,
        ratings: Option<&VulnerabilityRatings>,
    ) -> genpdf::elements::UnorderedList {
        let mut list = genpdf::elements::UnorderedList::new();

        for rating in ratings.iter().flat_map(|ratings| &ratings.0) {
            if let Some(lines) = self.rating_lines(rating) {
                let mut entry = genpdf::elements::LinearLayout::vertical();
                for line in lines {
                    entry.push(Paragraph::from(line));
                }
                list.push(entry);
            }
        }

        list
    }

    /// Builds the lines of a single rating: the severity with its method and source and, if the
    /// user wants them, the score and the vector.
    ///
    /// Returns `None` if there is nothing to show. That is the case for a rating without a
    /// severity, unless it has a score or a vector that is switched on.
    fn rating_lines(&self, rating: &VulnerabilityRating) -> Option<Vec<Vec<StyledString>>> {
        let vector = rating.vector.as_ref().filter(|v| !v.is_empty());
        let shown_score = rating
            .score
            .as_ref()
            .filter(|_| self.config.show_cvss_score);
        let shown_vector = vector.filter(|_| self.config.show_cvss_vector);

        if rating.severity.is_none() && shown_score.is_none() && shown_vector.is_none() {
            return None;
        }

        let severity = rating
            .severity
            .as_ref()
            .map_or_else(|| "N/A".to_string(), |severity| severity.to_string());
        let method = rating
            .score_method
            .clone()
            .or_else(|| vector.and_then(|v| Utils::method_from_vector(v)))
            .map_or_else(|| "N/A".to_string(), |method| method.to_string());

        let mut severity_line = vec![
            StyledString::new("Severity: ", self.indent_style.bold()),
            StyledString::new(format!("{severity} ({method}"), self.indent_style),
        ];

        if let Some(score) = shown_score {
            // the debug format keeps the decimal of whole numbers, 10.0 instead of 10
            severity_line.push(StyledString::new(
                format!(" — Score: {:?}", score.to_f32()),
                self.indent_style,
            ));
        }

        if let Some(source_name) = rating
            .vulnerability_source
            .as_ref()
            .and_then(|source| source.name.as_ref())
        {
            severity_line.push(StyledString::new(" — Source: ", self.indent_style));
            severity_line.push(StyledString::new(
                source_name.to_string(),
                self.indent_style,
            ));
        }

        severity_line.push(StyledString::new(")", self.indent_style));

        let mut lines = vec![severity_line];

        if let Some(vector) = shown_vector {
            let vector_style = self.version_style.with_font_size(8);
            lines.push(
                Utils::vector_pieces(vector)
                    .into_iter()
                    .map(|piece| StyledString::new(piece, vector_style))
                    .collect(),
            );
        }

        Some(lines)
    }

    /// Internal helper function specific for the Vulnerabilities section
    fn render_vulns(
        &self,
        mut doc: Document,
        vex: &Bom,
        comp_ref_map: &HashMap<&'b str, IndexedComponent>,
    ) -> Document {
        // First determine if vulnerabilities exist
        let mut vulns_available = false;
        if let Some(vulnerabilities) = &vex.vulnerabilities {
            vulns_available = !vulnerabilities.0.is_empty();
        }

        // Decide if we should show the vulnerabilities section at all
        let show_vulns_section = vulns_available || self.config.show_novulns_msg;

        if show_vulns_section {
            doc.push(Paragraph::default().styled_string("Vulnerabilities", self.header_style));
            doc.push(genpdf::elements::Break::new(1.0));
        }

        if let Some(vulnerabilities) = &vex.vulnerabilities {
            let mut vulns_ordered_list = genpdf::elements::OrderedList::new();

            // Add each vulnerability
            for vuln in &vulnerabilities.0 {
                let mut vuln_layout = genpdf::elements::LinearLayout::vertical();

                let published_date = vuln
                    .published
                    .as_ref()
                    .map(|e| format!(" -- Published: {}", e));
                let id_paragraph = if let Some(vuln_id) = &vuln.id {
                    // do we have a published date if yes append it to the cve
                    let mut para = Paragraph::default()
                        .styled_string("ID: ", self.normal_style)
                        .styled_string(format!("{vuln_id} "), self.cve_id_style);

                    if let Some(date) = published_date {
                        para.push_styled(date, self.cve_published_style);
                    }

                    para
                } else {
                    Paragraph::default().styled_string("ID: N/A", self.normal_style)
                };

                vuln_layout.push(id_paragraph);
                macro_rules! add_named_para {
    ($name:expr,$content:ident,$b_show_if_empty:expr) => {

                let content_unpacked_ref =
                    $content.as_ref().filter(|e| !e.is_empty());
                let name = format!("{}: ",$name);

                if let Some(desc) = content_unpacked_ref {
                    // we need to split around \n new line characters if they exist else they will be rendered as gibberish
                    let mut lines = desc.split('\n');
                    let first_line = lines.next().unwrap_or_default().trim(); // it is safe to unwrap here as we mapped the reference to return None when empty thus moving into the else branch and not here
                    vuln_layout.push(
                        Paragraph::default()
                            .styled_string(name, self.indent_style.bold())
                            .styled_string(first_line, self.indent_style),
                    );

                    for line in lines {
                        vuln_layout.push(
                            Paragraph::default().styled_string(line.trim(), self.indent_style),
                        )
                    }
                } else if $b_show_if_empty {
                    vuln_layout.push(
                        Paragraph::default()
                            .styled_string(name, self.indent_style.bold())
                            .styled_string("N/A", self.indent_style),
                    );
                };
    };
}
                let desc_ref = vuln.description.as_ref();
                add_named_para!("Description", desc_ref, true);
                // add recommendation
                let rec_ref = vuln.recommendation.as_ref();
                if rec_ref.is_some() {
                    vuln_layout.push(genpdf::elements::Break::new(0.25))
                };
                add_named_para!("Recommendation", rec_ref, false);

                // Line break after the CVE entry section
                vuln_layout.push(genpdf::elements::Break::new(0.5));

                // add our ratings list to the vuln layout
                vuln_layout.push(self.ratings_list(vuln.vulnerability_ratings.as_ref()));

                // add analysis results if they exist
                if let Some(analysis) = &vuln.vulnerability_analysis {
                    // no point showing the analysis if we have no state
                    if let Some(analysis_state) = &analysis.state {
                        let mut analysis_para_layout = genpdf::elements::LinearLayout::vertical();

                        analysis_para_layout.push(
                            Paragraph::default()
                                .styled_string("Analysis: ", self.indent_style.bold())
                                .styled_string(
                                    Utils::prettify_string_analysis(
                                        analysis_state.to_string().as_str(),
                                    ),
                                    Utils::get_style_analysis_state(analysis_state),
                                ),
                        );

                        // indented bullet points for analysis data
                        let mut analysis_details_ul = genpdf::elements::UnorderedList::new();

                        // handle responses if they exist
                        if let Some(responses) = &analysis.responses {
                            let mut responses_scentence =
                                Vec::<StyledString>::with_capacity(responses.len());

                            for response in responses {
                                responses_scentence.push(StyledString::new(
                                    Utils::prettify_string_analysis(response.to_string().as_str()),
                                    Utils::get_style_analysis_response(response),
                                ));
                            }

                            let responses_par = Utils::get_styled_vector_as_paragraph(
                                Some("Responses"),
                                responses_scentence,
                                self.indent_style,
                            );

                            analysis_details_ul.push(responses_par);
                        }

                        // handle justification if it exists
                        if let Some(justification) = &analysis.justification {
                            let justif_par = Utils::get_formatted_key_val_text(
                                "Justification",
                                &Utils::prettify_string_analysis(
                                    justification.to_string().as_str(),
                                ),
                                self.indent_style,
                            );

                            analysis_details_ul.push(justif_par)
                        }

                        // Show details if they exist
                        if let Some(details) = &analysis.detail {
                            analysis_details_ul.push(Utils::get_formatted_key_val_text(
                                "Details",
                                details,
                                self.indent_style,
                            ));
                        }

                        // add the finalized analysis section

                        analysis_para_layout.push(analysis_details_ul);

                        vuln_layout.push(genpdf::elements::Break::new(0.5));
                        vuln_layout.push(analysis_para_layout);
                    }
                }

                // add affected components to vulnerability
                if !comp_ref_map.is_empty() {
                    // get list of affected references
                    if let Some(affected_comps) = &vuln.vulnerability_targets {
                        let mut affected_comps_detailed: Vec<&IndexedComponent> =
                            Vec::with_capacity(affected_comps.0.len());

                        for comp in &affected_comps.0 {
                            if let Some(map_val) = comp_ref_map.get(comp.bom_ref.as_str()) {
                                affected_comps_detailed.push(map_val);
                            }
                        }

                        // Create our affected components paragraph
                        let mut affected_comp_para = Paragraph::default().styled_string(
                            "Affected Document Components : [ ",
                            self.indent_style.bold(),
                        );

                        for (i, affected_comp) in affected_comps_detailed.iter().enumerate() {
                            if i > 0 {
                                affected_comp_para.push(", ");
                            }

                            for part in Utils::component_label_parts(
                                affected_comp.name,
                                Some(affected_comp.version),
                                &affected_comp.ancestors,
                                self.comp_name_style,
                                self.version_style,
                                self.indent_style,
                            ) {
                                affected_comp_para.push(part);
                            }
                        }
                        affected_comp_para.push_styled(" ]", self.indent_style.bold());

                        // add our affected components to the vulnerability layout
                        vuln_layout.push(genpdf::elements::Break::new(0.5));
                        vuln_layout.push(affected_comp_para);
                    }
                }

                vuln_layout.push(genpdf::elements::Break::new(1));
                // Add vulnerability to numbered list of vulnerabilities
                vulns_ordered_list.push(vuln_layout);
            }

            // list_layout.push(ordered_list);
            doc.push(vulns_ordered_list);
            doc.push(genpdf::elements::Break::new(0.5));
        }

        //Add message if vulns are not available
        if !vulns_available && self.config.show_novulns_msg {
            let vulns_style = Style::new()
                .bold()
                .with_font_size(16)
                .with_color(Color::Rgb(0, 100, 0));

            doc.push(
                Paragraph::new("No Vulnerabilities reported")
                    .aligned(Alignment::Center)
                    .padded(genpdf::Margins::vh(10, 0))
                    .framed()
                    .styled(vulns_style),
            );
            doc.push(genpdf::elements::Break::new(1.0));
        }

        doc
    }

    fn render_components(&self, mut doc: Document, vex: &Bom) -> Document {
        if let Some(components) = &vex.components {
            doc.push(Paragraph::default().styled_string("Components", self.header_style));
            doc.push(genpdf::elements::Break::new(0.5));

            // nested components are listed right after their parent, carrying the
            // same `(via ...)` marker as the affected-components line
            for (component, ancestors) in Utils::flatten_components(components) {
                let mut name_para = Paragraph::default().styled_string("Name: ", self.indent_style);

                for part in Utils::component_label_parts(
                    &component.name,
                    None,
                    &ancestors,
                    self.comp_name_style,
                    self.version_style,
                    self.indent_style,
                ) {
                    name_para.push(part);
                }

                doc.push(name_para);

                if let Some(version) = &component.version {
                    doc.push(
                        Paragraph::default()
                            .styled_string("Version: ", self.indent_style)
                            .styled_string(format!("{version}"), self.version_style),
                    );
                } else if let Some(range) = &component.version_range {
                    let mut range_para =
                        Paragraph::default().styled_string("Version Range: ", self.indent_style);
                    range_para.extend(Utils::version_parts(range, self.version_style));
                    doc.push(range_para);
                }

                doc.push(genpdf::elements::Break::new(0.5));
            }
        }

        doc
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lib_utils::run_utils::{parse_vex_json, parse_vex_xml};
    use cyclonedx_bom::models::component::{Classification, Component, Components};
    use cyclonedx_bom::models::vulnerability_analysis::{
        ImpactAnalysisResponse, ImpactAnalysisState,
    };
    use cyclonedx_bom::prelude::NormalizedString;
    use genpdf::style::{Color, Style, StyledString};

    #[test]
    fn test_prettify_string_analysis() {
        assert_eq!(
            Utils::prettify_string_analysis("not_affected"),
            "Not Affected"
        );
        assert_eq!(
            Utils::prettify_string_analysis("code_not_reachable"),
            "Code Not Reachable"
        );
        assert_eq!(
            Utils::prettify_string_analysis("exploitable"),
            "Exploitable"
        );
        assert_eq!(Utils::prettify_string_analysis(""), "");
    }

    #[test]
    fn test_get_style_analysis_state_exploitable() {
        let state = ImpactAnalysisState::Exploitable;
        let style = Utils::get_style_analysis_state(&state);

        // Verify it returns a style (basic check)
        assert_eq!(style.font_size(), 10);
    }

    #[test]
    fn test_get_style_analysis_state_resolved() {
        let state = ImpactAnalysisState::Resolved;
        let style = Utils::get_style_analysis_state(&state);

        assert_eq!(style.font_size(), 10);
    }

    #[test]
    fn test_get_style_analysis_response_update() {
        let response = ImpactAnalysisResponse::Update;
        let style = Utils::get_style_analysis_response(&response);

        assert_eq!(style.font_size(), 10);
    }

    #[test]
    fn test_get_formatted_key_val_text() {
        let style = Style::new().with_font_size(10);
        let para = Utils::get_formatted_key_val_text("Description", "Test value", style);

        // Basic check that paragraph was created
        assert!(format!("{:?}", para).contains("Description"));
    }

    #[test]
    fn test_get_styled_vector_as_paragraph_with_key() {
        let style = Style::new().with_font_size(10);
        let red_style = Style::new().with_color(Color::Rgb(178, 34, 34));
        let items = vec![
            StyledString::new("Update", red_style),
            StyledString::new("Rollback", red_style),
        ];

        let para = Utils::get_styled_vector_as_paragraph(Some("Response"), items, style);

        // Basic check that paragraph contains expected content
        let debug_str = format!("{:?}", para);
        assert!(debug_str.contains("Response"));
    }

    #[test]
    fn test_get_styled_vector_as_paragraph_without_key() {
        let style = Style::new().with_font_size(10);
        let items = vec![StyledString::new("Item1", style)];

        let para = Utils::get_styled_vector_as_paragraph(None::<String>, items, style);

        // Basic check that paragraph was created
        let debug_str = format!("{:?}", para);
        assert!(debug_str.contains("Item1"));
    }

    #[test]
    fn test_get_styled_vector_as_paragraph_empty() {
        let style = Style::new().with_font_size(10);
        let items: Vec<StyledString> = vec![];

        let para = Utils::get_styled_vector_as_paragraph(Some("Empty"), items, style);

        // Should handle empty vector gracefully
        let debug_str = format!("{:?}", para);
        assert!(debug_str.contains("Empty"));
    }

    // --- nested components (see Utils::flatten_components) -------------------

    const NESTED_COMPONENTS_JSON: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/test_artifacts/bom_src/run_test/bom_vdr_with_nested_components.json"
    );
    const NESTED_COMPONENTS_XML: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/test_artifacts/bom_src/run_test_xml/bom_xml_vdr_with_nested_components.xml"
    );
    const NESTED_EDGE_CASES_JSON: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/test_artifacts/bom_src/run_test/bom_vdr_with_nested_edge_cases.json"
    );
    const NESTED_EDGE_CASES_XML: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/test_artifacts/bom_src/run_test_xml/bom_xml_vdr_with_nested_edge_cases.xml"
    );

    /// Builds a component with an optional version, an optional bom-ref and an
    /// optional list of nested components.
    fn make_component(
        name: &str,
        version: Option<&str>,
        bom_ref: Option<&str>,
        children: Vec<Component>,
    ) -> Component {
        let mut component = Component::new(
            Classification::Library,
            name,
            version.unwrap_or_default(),
            bom_ref.map(str::to_string),
        );
        // Component::new always sets a version, so reset it for the version-less case
        component.version = version.map(NormalizedString::new);

        if !children.is_empty() {
            component.components = Some(Components(children));
        }

        component
    }

    /// Concatenates the text of styled fragments, dropping the styling. Used to
    /// assert the rendered wording without reaching into the PDF.
    fn parts_text(parts: &[StyledString]) -> String {
        parts.iter().map(|part| part.s.as_str()).collect()
    }

    fn via_text(ancestors: &[Ancestor]) -> String {
        let style = Style::new();
        parts_text(&Utils::via_suffix_parts(ancestors, style, style, style))
    }

    /// The affected-components wording per vulnerability, as rendered by
    /// `render_vulns`: `(vulnerability id, comma separated component labels)`.
    fn affected_labels(vex: &Bom) -> Vec<(String, String)> {
        let style = Style::new();
        let index = Utils::index_components(
            vex.components
                .as_ref()
                .expect("fixture must carry components"),
        );

        vex.vulnerabilities
            .as_ref()
            .expect("fixture must carry vulnerabilities")
            .0
            .iter()
            .map(|vuln| {
                let id = vuln
                    .id
                    .as_ref()
                    .map(ToString::to_string)
                    .unwrap_or_default();
                let label = vuln
                    .vulnerability_targets
                    .as_ref()
                    .map(|targets| {
                        targets
                            .0
                            .iter()
                            .filter_map(|target| index.get(target.bom_ref.as_str()))
                            .map(|indexed| {
                                parts_text(&Utils::component_label_parts(
                                    indexed.name,
                                    Some(indexed.version),
                                    &indexed.ancestors,
                                    style,
                                    style,
                                    style,
                                ))
                            })
                            .collect::<Vec<_>>()
                            .join(", ")
                    })
                    .unwrap_or_default();

                (id, label)
            })
            .collect()
    }

    /// The `Name:` wording of the components section, in rendering order.
    fn component_labels(vex: &Bom) -> Vec<String> {
        let style = Style::new();

        Utils::flatten_components(
            vex.components
                .as_ref()
                .expect("fixture must carry components"),
        )
        .iter()
        .map(|(component, ancestors)| {
            parts_text(&Utils::component_label_parts(
                &component.name,
                None,
                ancestors,
                style,
                style,
                style,
            ))
        })
        .collect()
    }

    #[test]
    fn test_index_components_flat_list_has_no_ancestors() {
        let components = Components(vec![
            make_component("libalpha", Some("1.0.0"), Some("ref-a"), vec![]),
            make_component("libbeta", Some("2.1"), Some("ref-b"), vec![]),
        ]);

        let index = Utils::index_components(&components);

        assert_eq!(index.len(), 2);
        assert_eq!(index["ref-a"].name, "libalpha");
        assert_eq!(index["ref-a"].version, "1.0.0");
        assert!(index["ref-a"].ancestors.is_empty());
        assert_eq!(index["ref-b"].name, "libbeta");
        assert_eq!(index["ref-b"].version, "2.1");
        assert!(index["ref-b"].ancestors.is_empty());
    }

    #[test]
    fn test_index_components_keeps_undefined_version_fallback() {
        let components = Components(vec![make_component(
            "libalpha",
            None,
            Some("ref-a"),
            vec![],
        )]);

        let index = Utils::index_components(&components);

        assert_eq!(index["ref-a"].version, "undefined");
    }

    #[test]
    fn test_version_range_is_used_if_there_is_no_version() {
        const RANGE: &str = "vers:generic/>=8.7.1|<9.0.0";

        let mut parent = make_component(
            "libalpha",
            None,
            Some("ref-a"),
            vec![make_component(
                "libbeta",
                Some("1.0"),
                Some("ref-b"),
                vec![],
            )],
        );
        parent.version_range = Some(RANGE.to_string());
        let components = Components(vec![parent]);

        let index = Utils::index_components(&components);

        assert_eq!(index["ref-a"].version, RANGE);
        assert_eq!(index["ref-b"].version, "1.0");
        assert_eq!(index["ref-b"].ancestors[0].version, Some(RANGE));
    }

    #[test]
    fn test_version_parts_split_ranges_only() {
        let texts = |version| {
            Utils::version_parts(version, Style::new())
                .into_iter()
                .map(|part| part.s)
                .collect::<Vec<_>>()
        };

        assert_eq!(texts("1.2.3"), ["1.2.3"]);
        assert_eq!(
            texts("vers:generic/>=8.7.1|<9.0.0"),
            ["vers:generic/>=8.7.1|", "<9.0.0"]
        );
    }

    #[test]
    fn test_index_components_one_nested_level() {
        let components = Components(vec![make_component(
            "platform-x",
            Some("0.55.2"),
            Some("ref-px"),
            vec![make_component(
                "openssl",
                Some("3.6.3"),
                Some("ref-openssl"),
                vec![],
            )],
        )]);

        let index = Utils::index_components(&components);

        assert_eq!(index.len(), 2);
        assert!(index["ref-px"].ancestors.is_empty());

        let nested = &index["ref-openssl"];
        assert_eq!(nested.name, "openssl");
        assert_eq!(nested.version, "3.6.3");
        assert_eq!(
            nested.ancestors,
            vec![Ancestor {
                name: "platform-x",
                version: Some("0.55.2"),
            }]
        );
    }

    #[test]
    fn test_index_components_two_levels_are_outermost_first() {
        let components = Components(vec![make_component(
            "platform-x",
            Some("0.55.2"),
            Some("ref-px"),
            vec![make_component(
                "sdk-y",
                Some("8.0"),
                Some("ref-sdk"),
                vec![make_component(
                    "zlib",
                    Some("1.3.1"),
                    Some("ref-zlib"),
                    vec![],
                )],
            )],
        )]);

        let index = Utils::index_components(&components);

        assert_eq!(index.len(), 3);
        assert_eq!(
            index["ref-zlib"].ancestors,
            vec![
                Ancestor {
                    name: "platform-x",
                    version: Some("0.55.2"),
                },
                Ancestor {
                    name: "sdk-y",
                    version: Some("8.0"),
                },
            ]
        );
    }

    #[test]
    fn test_index_components_ancestor_without_version() {
        let components = Components(vec![make_component(
            "platform-z",
            None,
            Some("ref-pz"),
            vec![make_component(
                "libgamma",
                Some("1.0"),
                Some("ref-gamma"),
                vec![],
            )],
        )]);

        let index = Utils::index_components(&components);

        assert_eq!(
            index["ref-gamma"].ancestors,
            vec![Ancestor {
                name: "platform-z",
                version: None,
            }]
        );
    }

    #[test]
    fn test_index_components_duplicate_bom_ref_last_one_wins() {
        let components = Components(vec![
            make_component("first", Some("1.0"), Some("ref-dup"), vec![]),
            make_component("second", Some("2.0"), Some("ref-dup"), vec![]),
        ]);

        let index = Utils::index_components(&components);

        assert_eq!(index.len(), 1);
        assert_eq!(index["ref-dup"].name, "second");
    }

    #[test]
    fn test_index_components_parent_without_bom_ref_still_names_children() {
        let components = Components(vec![make_component(
            "bundle-w",
            Some("3.0"),
            None,
            vec![make_component(
                "libdelta",
                Some("4.2"),
                Some("ref-delta"),
                vec![],
            )],
        )]);

        let index = Utils::index_components(&components);

        // the parent itself cannot be referenced, but it is still an ancestor
        assert_eq!(index.len(), 1);
        assert_eq!(
            index["ref-delta"].ancestors,
            vec![Ancestor {
                name: "bundle-w",
                version: Some("3.0"),
            }]
        );
    }

    #[test]
    fn test_flatten_components_is_depth_first_in_document_order() {
        let components = Components(vec![
            make_component("libalpha", Some("1.0.0"), Some("ref-a"), vec![]),
            make_component(
                "platform-x",
                Some("0.55.2"),
                Some("ref-px"),
                vec![make_component(
                    "sdk-y",
                    Some("8.0"),
                    Some("ref-sdk"),
                    vec![make_component(
                        "zlib",
                        Some("1.3.1"),
                        Some("ref-zlib"),
                        vec![],
                    )],
                )],
            ),
            make_component("libbeta", Some("2.1"), Some("ref-b"), vec![]),
        ]);

        let flattened: Vec<&str> = Utils::flatten_components(&components)
            .iter()
            .map(|(component, _)| &*component.name)
            .collect();

        assert_eq!(
            flattened,
            vec!["libalpha", "platform-x", "sdk-y", "zlib", "libbeta"]
        );
    }

    #[test]
    fn test_via_suffix_parts_wording() {
        assert_eq!(via_text(&[]), "");
        assert_eq!(
            via_text(&[Ancestor {
                name: "a",
                version: Some("1"),
            }]),
            " (via a: 1)"
        );
        assert_eq!(
            via_text(&[
                Ancestor {
                    name: "a",
                    version: Some("1"),
                },
                Ancestor {
                    name: "b",
                    version: None,
                },
            ]),
            " (via a: 1 > b)"
        );
    }

    #[test]
    fn test_via_suffix_parts_reuse_component_and_version_styles() {
        let name_style = Style::new().with_color(Color::Rgb(1, 2, 3));
        let version_style = Style::new().with_color(Color::Rgb(4, 5, 6));
        let glue_style = Style::new().with_color(Color::Rgb(7, 8, 9));

        let parts = Utils::via_suffix_parts(
            &[Ancestor {
                name: "platform-x",
                version: Some("0.55.2"),
            }],
            name_style,
            version_style,
            glue_style,
        );

        let styled: Vec<(&str, Style)> = parts
            .iter()
            .map(|part| (part.s.as_str(), part.style))
            .collect();

        assert_eq!(styled[0].0, " (via ");
        assert_eq!(styled[0].1.color(), glue_style.color());
        assert_eq!(styled[1].0, "platform-x");
        assert_eq!(styled[1].1.color(), name_style.color());
        assert_eq!(styled[2].0, ": 0.55.2");
        assert_eq!(styled[2].1.color(), version_style.color());
        assert_eq!(styled[3].0, ")");
        assert_eq!(styled[3].1.color(), glue_style.color());
    }

    #[test]
    fn test_component_label_parts_without_version_omits_colon() {
        let style = Style::new();

        assert_eq!(
            parts_text(&Utils::component_label_parts(
                "openssl",
                None,
                &[Ancestor {
                    name: "platform-x",
                    version: Some("0.55.2"),
                }],
                style,
                style,
                style,
            )),
            "openssl (via platform-x: 0.55.2)"
        );
    }

    #[test]
    fn test_xml_reader_keeps_nested_components() {
        let vex = parse_vex_xml(NESTED_COMPONENTS_XML).expect("fixture must parse");
        let components = vex.components.expect("fixture must carry components");

        let platform_x = components
            .0
            .iter()
            .find(|component| &*component.name == "platform-x")
            .expect("platform-x must be present");
        let nested = platform_x
            .components
            .as_ref()
            .expect("nested components must survive the XML reader");

        assert_eq!(nested.0.len(), 3);
        let sdk_y = nested
            .0
            .iter()
            .find(|component| &*component.name == "sdk-y")
            .expect("sdk-y must be present");
        assert_eq!(
            sdk_y
                .components
                .as_ref()
                .expect("second nesting level must survive")
                .0
                .len(),
            1
        );
    }

    /// The expected affected-components wording of the nested fixtures, shared by
    /// the JSON and XML cases since both formats carry the same document.
    fn expected_nested_affected_labels() -> Vec<(String, String)> {
        [
            ("CVE-2099-0001", "libalpha: 1.0.0"),
            ("CVE-2099-0002", "openssl: 3.6.3 (via platform-x: 0.55.2)"),
            ("CVE-2099-0003", "node.js: 24.17.0 (via platform-x: 0.55.2)"),
            (
                "CVE-2099-0004",
                "zlib: 1.3.1 (via platform-x: 0.55.2 > sdk-y: 8.0)",
            ),
            ("CVE-2099-0005", "platform-x: 0.55.2"),
            ("CVE-2099-0006", "openssl: 3.6.3 (via platform-x: 0.55.2)"),
        ]
        .iter()
        .map(|(id, label)| (id.to_string(), label.to_string()))
        .collect()
    }

    fn expected_edge_case_affected_labels() -> Vec<(String, String)> {
        [
            ("CVE-2099-0101", "libgamma: 1.0 (via platform-z)"),
            ("CVE-2099-0102", "libdelta: 4.2 (via bundle-w: 3.0)"),
            // unresolved ref: unchanged, nothing is listed
            ("CVE-2099-0103", ""),
        ]
        .iter()
        .map(|(id, label)| (id.to_string(), label.to_string()))
        .collect()
    }

    #[test]
    fn test_nested_fixture_affected_labels_json() {
        let vex = parse_vex_json(NESTED_COMPONENTS_JSON).expect("fixture must parse");
        assert_eq!(affected_labels(&vex), expected_nested_affected_labels());
    }

    #[test]
    fn test_nested_fixture_affected_labels_xml() {
        let vex = parse_vex_xml(NESTED_COMPONENTS_XML).expect("fixture must parse");
        assert_eq!(affected_labels(&vex), expected_nested_affected_labels());
    }

    #[test]
    fn test_nested_edge_cases_affected_labels_json() {
        let vex = parse_vex_json(NESTED_EDGE_CASES_JSON).expect("fixture must parse");
        assert_eq!(affected_labels(&vex), expected_edge_case_affected_labels());
    }

    #[test]
    fn test_nested_edge_cases_affected_labels_xml() {
        let vex = parse_vex_xml(NESTED_EDGE_CASES_XML).expect("fixture must parse");
        assert_eq!(affected_labels(&vex), expected_edge_case_affected_labels());
    }

    #[test]
    fn test_nested_fixture_component_section_order_json() {
        let vex = parse_vex_json(NESTED_COMPONENTS_JSON).expect("fixture must parse");

        assert_eq!(
            component_labels(&vex),
            vec![
                "libalpha",
                "platform-x",
                "openssl (via platform-x: 0.55.2)",
                "node.js (via platform-x: 0.55.2)",
                "sdk-y (via platform-x: 0.55.2)",
                "zlib (via platform-x: 0.55.2 > sdk-y: 8.0)",
                "libbeta",
            ]
        );
    }

    #[test]
    fn test_nested_edge_cases_component_section_order_xml() {
        let vex = parse_vex_xml(NESTED_EDGE_CASES_XML).expect("fixture must parse");

        assert_eq!(
            component_labels(&vex),
            vec![
                "platform-z",
                "libgamma (via platform-z)",
                "bundle-w",
                "libdelta (via bundle-w: 3.0)",
            ]
        );
    }

    // --- ratings --------------------------------------------------------------

    const RATING_VARIANTS_JSON: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/test_artifacts/bom_src/run_test/bom_vdr_with_rating_variants.json"
    );

    fn rating_variants() -> Vulnerabilities {
        parse_vex_json(RATING_VARIANTS_JSON)
            .expect("Failed to parse rating variants")
            .vulnerabilities
            .expect("The fixture has vulnerabilities")
    }

    /// Text of every rating shown for the vulnerability at `index`
    fn shown_ratings(config: Config, index: usize) -> Vec<String> {
        let generator = PdfGenerator::new(Arc::new(config));
        rating_variants().0[index]
            .vulnerability_ratings
            .iter()
            .flat_map(|ratings| &ratings.0)
            .filter_map(|rating| generator.rating_lines(rating))
            .map(|lines| {
                lines
                    .iter()
                    .map(|line| line.iter().map(|part| part.s.as_str()).collect::<String>())
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .collect()
    }

    #[test]
    fn test_method_from_vector() {
        for (vector, expected) in [
            ("CVSS:4.0/AV:N/AC:L", Some(ScoreMethod::CVSSv4)),
            ("CVSS:3.1/AV:N/AC:L", Some(ScoreMethod::CVSSv31)),
            ("CVSS:3.0/AV:N/AC:L", Some(ScoreMethod::CVSSv3)),
            ("AV:N/AC:L/Au:N/C:P", Some(ScoreMethod::CVSSv2)),
            ("(AV:N/AC:L/Au:N/C:P)", Some(ScoreMethod::CVSSv2)),
            // v3 metrics without the mandatory prefix, a future version, OWASP, nonsense
            ("AV:N/AC:L/PR:N/UI:N", None),
            ("CVSS:5.0/AV:N/Au:N", None),
            ("SL:1/M:4/O:4/S:9", None),
            ("", None),
        ] {
            assert_eq!(Utils::method_from_vector(vector), expected, "{vector}");
        }
    }

    #[test]
    fn test_vector_pieces_keep_every_character() {
        let long_metric = "é".repeat(100);
        for vector in ["CVSS:3.1/AV:N/AC:L", "no-slash", "/", "", &long_metric] {
            let pieces = Utils::vector_pieces(vector);
            assert_eq!(pieces.concat(), vector);
            assert!(pieces.iter().all(|piece| piece.chars().count() <= 40));
        }
        assert_eq!(
            Utils::vector_pieces("CVSS:3.1/AV:N/AC:L"),
            ["CVSS:3.1/", "AV:N/", "AC:L"]
        );
    }

    #[test]
    fn test_ratings_by_default() {
        let shown = |index| shown_ratings(Config::default(), index);

        assert_eq!(
            shown(0),
            [
                "Severity: critical (CVSSv4 — Source: NVD)",
                "Severity: high (CVSSv31 — Source: NVD)"
            ]
        );
        assert_eq!(shown(2), ["Severity: high (CVSSv2)"]);
        // neither a method nor a vector to read it from
        assert_eq!(shown(5), ["Severity: low (N/A)"]);
        // no severity, so there is nothing to show
        assert!(shown(3).is_empty());
        assert!(shown(4).is_empty());
        assert!(shown(6).is_empty());
    }

    #[test]
    fn test_ratings_with_score() {
        let shown = |index| shown_ratings(Config::default().show_cvss_score(true), index);

        assert_eq!(shown(2), ["Severity: high (CVSSv2 — Score: 10.0)"]);
        assert_eq!(
            shown(3),
            ["Severity: N/A (CVSSv31 — Score: 5.3 — Source: NVD)"]
        );
        // has only a vector, which is still switched off
        assert!(shown(4).is_empty());
    }

    #[test]
    fn test_ratings_with_vector() {
        let shown = |index| shown_ratings(Config::default().show_cvss_vector(true), index);

        assert_eq!(
            shown(4),
            ["Severity: N/A (CVSSv3)\nCVSS:3.0/AV:L/AC:H/PR:L/UI:N/S:U/C:H/I:N/A:N"]
        );
        // has only a score, which is still switched off
        assert!(shown(3).is_empty());
    }

    // --- executive summary ----------------------------------------------------

    #[test]
    fn test_count_by_severity() {
        let vulnerabilities = rating_variants();
        let counts = Utils::count_by_severity(&vulnerabilities);

        assert_eq!(
            counts,
            [
                (SeverityLevel::Critical, 1),
                (SeverityLevel::High, 1),
                (SeverityLevel::Medium, 2),
                (SeverityLevel::Low, 1),
                (SeverityLevel::Info, 0),
                (SeverityLevel::None, 0),
                // score only, vector only, no ratings
                (SeverityLevel::Unknown, 3),
            ]
        );
        assert_eq!(
            counts.iter().map(|(_, count)| count).sum::<usize>(),
            vulnerabilities.0.len()
        );
    }

    #[test]
    fn test_highest_severity_ignores_the_order_of_ratings() {
        let rating = |severity| VulnerabilityRating::new(None, severity, None);
        let mut vuln = Vulnerability::new(None);
        vuln.vulnerability_ratings = Some(VulnerabilityRatings(vec![
            rating(Some(Severity::None)),
            rating(Some(Severity::High)),
            rating(None),
            rating(Some(Severity::Unknown)),
        ]));

        assert_eq!(Utils::highest_severity(&vuln), SeverityLevel::High);
    }

    #[test]
    fn test_count_settled() {
        // one not affected, one resolved, the others without an analysis
        assert_eq!(Utils::count_settled(&rating_variants()), 2);
    }
}
