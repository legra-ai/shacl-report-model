#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

//! Typed SHACL validation report values without an RDF-store dependency.

mod activity;
mod assignment;
mod conformance;
mod error;
mod message;
mod report;
mod result;
mod shapes_graph_conformance;
mod term;
pub mod vocabulary;

pub use activity::{ShaclActivity, ShaclAgent, UsedGraphRole};
pub use assignment::{ShapeAssignment, ShapeAssignments};
pub use conformance::ConformanceDisallows;
pub use error::ReportModelError;
pub use message::ResultMessages;
pub use report::ValidationReport;
pub use result::ValidationResult;
pub use shacl_structural_model::{Severity, ShaclPath};
pub use shapes_graph_conformance::ConformsToShapesGraph;
pub use term::{MessageTerm, ReportTerm, ShapeTerm};

#[cfg(doctest)]
mod documentation_tests;
