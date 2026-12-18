//! SHACL 1.2 processing provenance (`sh:ShaclActivity`, `sh:ShaclAgent`).

use rdf_structural_model::Subject;

use crate::{ReportModelError, vocabulary};

/// A SHACL agent: "an agent that bears responsibility for a SHACL activity
/// taking place." The draft defines no property of its own, so the model
/// holds its identity.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct ShaclAgent(Subject);

impl ShaclAgent {
    /// Identify an agent by IRI or blank node.
    #[must_use]
    pub const fn new(id: Subject) -> Self {
        Self(id)
    }

    /// The agent's node.
    #[must_use]
    pub const fn id(&self) -> &Subject {
        &self.0
    }
}

/// The graph role an activity used, one per `sh:used*Graph` property.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum UsedGraphRole {
    /// `sh:usedDataGraph`.
    Data,
    /// `sh:usedShapesGraph`.
    Shapes,
    /// `sh:usedRulesGraph`.
    Rules,
}

impl UsedGraphRole {
    /// The full IRI of the property recording this role.
    #[must_use]
    pub const fn property_iri(self) -> &'static str {
        match self {
            Self::Data => vocabulary::USED_DATA_GRAPH,
            Self::Shapes => vocabulary::USED_SHAPES_GRAPH,
            Self::Rules => vocabulary::USED_RULES_GRAPH,
        }
    }
}

/// A SHACL activity: "an activity during which SHACL processing takes place."
///
/// Each `sh:used*Graph` property lists distinct graphs. A graph may appear
/// under several roles, for example as both shapes and data graph.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "ActivityRecord")]
pub struct ShaclActivity {
    id: Subject,
    used_data_graphs: Vec<Subject>,
    used_shapes_graphs: Vec<Subject>,
    used_rules_graphs: Vec<Subject>,
}

impl ShaclActivity {
    /// An activity that records no used graphs yet.
    #[must_use]
    pub const fn new(id: Subject) -> Self {
        Self {
            id,
            used_data_graphs: Vec::new(),
            used_shapes_graphs: Vec::new(),
            used_rules_graphs: Vec::new(),
        }
    }

    /// Record a used graph in a role.
    ///
    /// # Errors
    ///
    /// Returns [`ReportModelError::DuplicateUsedGraph`] if the graph is already
    /// recorded in that role.
    pub fn try_with_used_graph(
        mut self,
        role: UsedGraphRole,
        graph: Subject,
    ) -> Result<Self, ReportModelError> {
        let graphs = self.graphs_mut(role);
        if graphs.contains(&graph) {
            return Err(ReportModelError::DuplicateUsedGraph {
                property: role.property_iri(),
            });
        }
        graphs.push(graph);
        Ok(self)
    }

    /// The activity's node.
    #[must_use]
    pub const fn id(&self) -> &Subject {
        &self.id
    }

    /// The graphs used in a role.
    #[must_use]
    pub fn used_graphs(&self, role: UsedGraphRole) -> &[Subject] {
        match role {
            UsedGraphRole::Data => &self.used_data_graphs,
            UsedGraphRole::Shapes => &self.used_shapes_graphs,
            UsedGraphRole::Rules => &self.used_rules_graphs,
        }
    }

    const fn graphs_mut(&mut self, role: UsedGraphRole) -> &mut Vec<Subject> {
        match role {
            UsedGraphRole::Data => &mut self.used_data_graphs,
            UsedGraphRole::Shapes => &mut self.used_shapes_graphs,
            UsedGraphRole::Rules => &mut self.used_rules_graphs,
        }
    }
}

/// The unchecked wire form of [`ShaclActivity`].
#[derive(serde::Deserialize)]
#[serde(rename = "ShaclActivity", deny_unknown_fields)]
struct ActivityRecord {
    id: Subject,
    used_data_graphs: Vec<Subject>,
    used_shapes_graphs: Vec<Subject>,
    used_rules_graphs: Vec<Subject>,
}

impl TryFrom<ActivityRecord> for ShaclActivity {
    type Error = ReportModelError;

    fn try_from(record: ActivityRecord) -> Result<Self, Self::Error> {
        let roles = [
            (UsedGraphRole::Data, record.used_data_graphs),
            (UsedGraphRole::Shapes, record.used_shapes_graphs),
            (UsedGraphRole::Rules, record.used_rules_graphs),
        ];
        roles
            .into_iter()
            .flat_map(|(role, graphs)| graphs.into_iter().map(move |graph| (role, graph)))
            .try_fold(Self::new(record.id), |activity, (role, graph)| {
                activity.try_with_used_graph(role, graph)
            })
    }
}
