use super::{Document, DocumentColumn, DocumentSelection, GeneratedDomain, InputSpec};
use crate::{Error, InputSource, SourceIdentity};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

/// Validated decimal display precision for worked results.
///
/// Formatting rounds the represented binary64 value to nearest, ties to even,
/// and preserves the sign of a rounded negative zero.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct DisplaySettings {
    decimal_places: u8,
}
impl DisplaySettings {
    /// Set decimal places from 0 through 15.
    ///
    /// # Errors
    /// Returns InvalidPrecision if the requested precision exceeds 15.
    pub fn new(decimal_places: u8) -> Result<Self, Error> {
        if decimal_places > 15 {
            return Err(Error::InvalidPrecision);
        }
        Ok(Self { decimal_places })
    }
    /// Return the recorded number of decimal places.
    pub fn decimal_places(self) -> u8 {
        self.decimal_places
    }
}
impl Default for DisplaySettings {
    fn default() -> Self {
        Self { decimal_places: 2 }
    }
}

/// The input boundary used for a successful run.
#[derive(Debug, Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum InputKind {
    /// Bytes supplied by the host resolver.
    External,
    /// Deterministic coordinates generated from this range.
    Generated(GeneratedDomain),
}

/// The kind of named graph node.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum ProvenanceNodeKind {
    /// A numeric derived column.
    Column,
    /// A predicate selection.
    Selection,
}

/// A named node and its direct numeric dependencies.
#[derive(Debug, Clone)]
pub struct ProvenanceNode {
    name: String,
    kind: ProvenanceNodeKind,
    dependencies: Vec<String>,
}
impl ProvenanceNode {
    /// Return the authored name.
    pub fn name(&self) -> &str {
        &self.name
    }
    /// Return the node kind.
    pub fn kind(&self) -> ProvenanceNodeKind {
        self.kind
    }
    /// Return direct dependencies in first-use order.
    pub fn dependencies(&self) -> &[String] {
        &self.dependencies
    }
}

/// Immutable provenance for one successful document evaluation.
#[derive(Debug, Clone)]
pub struct DocumentProvenance {
    document_id: String,
    location: PathBuf,
    source_sha256: String,
    input: SourceIdentity,
    kind: InputKind,
    parameters: Vec<(String, f64)>,
    nodes: Vec<ProvenanceNode>,
    software: String,
    display: DisplaySettings,
    identity: String,
}
impl DocumentProvenance {
    pub(super) fn build(
        document: &Document,
        input: &InputSource,
        parameters: Vec<(String, f64)>,
        columns: &[DocumentColumn],
        selections: &[DocumentSelection],
        display: DisplaySettings,
    ) -> Self {
        let kind = match &document.spec.input {
            InputSpec::External { .. } => InputKind::External,
            InputSpec::Generated(domain) => InputKind::Generated(domain.clone()),
        };
        let nodes = columns
            .iter()
            .map(|c| ProvenanceNode {
                name: c.name().into(),
                kind: ProvenanceNodeKind::Column,
                dependencies: c.dependencies().into(),
            })
            .chain(selections.iter().map(|s| ProvenanceNode {
                name: s.name().into(),
                kind: ProvenanceNodeKind::Selection,
                dependencies: s.dependencies().into(),
            }))
            .collect();
        let mut result = Self {
            document_id: document.id().into(),
            location: document.location().into(),
            source_sha256: format!("{:x}", Sha256::digest(document.source().as_bytes())),
            input: input.identity().clone(),
            kind,
            parameters,
            nodes,
            software: concat!(env!("CARGO_PKG_NAME"), "/", env!("CARGO_PKG_VERSION")).into(),
            display,
            identity: String::new(),
        };
        result.identity = result.digest();
        result
    }
    fn digest(&self) -> String {
        fn frame(hash: &mut Sha256, bytes: &[u8]) {
            hash.update((bytes.len() as u64).to_be_bytes());
            hash.update(bytes);
        }
        let mut h = Sha256::new();
        frame(&mut h, b"mathscribe-run-v1");
        frame(&mut h, b"1");
        frame(&mut h, self.document_id.as_bytes());
        frame(&mut h, self.location.as_os_str().as_encoded_bytes());
        frame(&mut h, self.source_sha256.as_bytes());
        for s in [
            self.input.id(),
            self.input.version(),
            self.input.schema(),
            self.input.sha256(),
        ] {
            frame(&mut h, s.as_bytes());
        }
        match &self.kind {
            InputKind::External => frame(&mut h, b"external"),
            InputKind::Generated(d) => {
                frame(&mut h, b"generated");
                frame(&mut h, d.variable().as_bytes());
                for n in [d.start(), d.end(), d.step()] {
                    frame(&mut h, &n.to_be_bytes());
                }
            }
        }
        frame(&mut h, &(self.parameters.len() as u64).to_be_bytes());
        for (name, value) in &self.parameters {
            frame(&mut h, name.as_bytes());
            frame(&mut h, &value.to_bits().to_be_bytes());
        }
        frame(&mut h, &(self.nodes.len() as u64).to_be_bytes());
        for node in &self.nodes {
            frame(
                &mut h,
                match node.kind {
                    ProvenanceNodeKind::Column => b"column",
                    ProvenanceNodeKind::Selection => b"selection",
                },
            );
            frame(&mut h, node.name.as_bytes());
            frame(&mut h, &(node.dependencies.len() as u64).to_be_bytes());
            for dep in &node.dependencies {
                frame(&mut h, dep.as_bytes());
            }
        }
        frame(&mut h, self.software.as_bytes());
        frame(&mut h, &[self.display.decimal_places()]);
        format!("{:x}", h.finalize())
    }
    pub(super) fn with_display(&self, display: DisplaySettings) -> Self {
        let mut result = self.clone();
        result.display = display;
        result.identity = result.digest();
        result
    }
    /// Return the document schema version.
    pub fn schema(&self) -> u32 {
        1
    }
    /// Return the authored document identifier.
    pub fn document_id(&self) -> &str {
        &self.document_id
    }
    /// Return the supplied document location.
    pub fn location(&self) -> &Path {
        &self.location
    }
    /// Return the SHA256 of the exact TOML bytes.
    pub fn source_sha256(&self) -> &str {
        &self.source_sha256
    }
    /// Return the identity of the captured input bytes and labels.
    pub fn input(&self) -> &SourceIdentity {
        &self.input
    }
    /// Return the input kind and any generated range.
    pub fn input_kind(&self) -> &InputKind {
        &self.kind
    }
    /// Return the effective parameter values.
    pub fn parameters(&self) -> &[(String, f64)] {
        &self.parameters
    }
    /// Return named columns and selections in declaration order within each kind.
    pub fn nodes(&self) -> &[ProvenanceNode] {
        &self.nodes
    }
    /// Return the software name and version.
    pub fn software(&self) -> &str {
        &self.software
    }
    /// Return the recorded display settings.
    pub fn display(&self) -> DisplaySettings {
        self.display
    }
    /// Return the deterministic SHA256 run identity.
    pub fn identity(&self) -> &str {
        &self.identity
    }
}
