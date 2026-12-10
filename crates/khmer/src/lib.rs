//! Khmer text tools: normalization, checking, folding and confusable skeletons,
//! following Unicode Technical Note #61.
#![forbid(unsafe_code)]

mod category;
mod check;
mod cluster;
mod confusable;
mod fold;
mod normalize;
mod patterns;

pub use category::{category, Category};
#[doc(hidden)]
pub use check::mark;
pub use check::{check, Problem, ProblemKind};
pub use cluster::{clusters, Cluster, Clusters};
pub use confusable::{confusable, skeleton};
pub use fold::{fold, FoldOptions};
pub use normalize::{normalize, normalize_with, Change, Normalized, Reason};

/// Version of the normalization rules; output is stable within a version.
pub const RULES_VERSION: &str = "1";

/// Language variant: Modern Khmer or Middle Khmer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Lang {
    #[default]
    Km,
    Xhm,
}
