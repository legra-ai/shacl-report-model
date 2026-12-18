//! SHACL 1.2 conformance claims (`sh:conformsToShapesGraph`).

use rdf_structural_model::Subject;

/// A data graph's claim that it conforms to a shapes graph.
///
/// `sh:conformsToShapesGraph` has domain `sh:DataGraph` and range
/// `sh:ShapesGraph`. It is a statement about graphs, not part of a report; a
/// validator checks it by validating the data graph against the shapes graph.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename = "ConformsToShapesGraph", deny_unknown_fields)]
pub struct ConformsToShapesGraph {
    data_graph: Subject,
    shapes_graph: Subject,
}

impl ConformsToShapesGraph {
    /// Record that `data_graph` claims conformance to `shapes_graph`.
    #[must_use]
    pub const fn new(data_graph: Subject, shapes_graph: Subject) -> Self {
        Self {
            data_graph,
            shapes_graph,
        }
    }

    /// The claiming data graph.
    #[must_use]
    pub const fn data_graph(&self) -> &Subject {
        &self.data_graph
    }

    /// The shapes graph it claims to conform to.
    #[must_use]
    pub const fn shapes_graph(&self) -> &Subject {
        &self.shapes_graph
    }
}
