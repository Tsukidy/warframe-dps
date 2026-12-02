//! Curated data in the pipeline (pipeline.md §6.1, §6.3): the per-item and Incarnon family files of `data/curated/`
//! (loaded by `wfd_model::curated` through [`crate::InputTree::load_curated`]) and the curator tools
//! `wfd-datagen curate todo|scaffold|rebind|render` ([`cli`]). Owner: T19.

pub mod cli;
pub mod merge;
