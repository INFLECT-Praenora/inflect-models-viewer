//! INFLECT Models Viewer: search the project's models and look at a model's
//! metadata, statistics, interaction network, Antimony and SBML. The page is `app`; the
//! `build_data` tool (src/bin) makes the files it reads.

pub mod antimony;
pub mod app;
pub mod cache;
pub mod derive;
pub mod metadata;
pub mod network;
pub mod network_view;
pub mod search;
pub mod stats;
pub mod transform;
