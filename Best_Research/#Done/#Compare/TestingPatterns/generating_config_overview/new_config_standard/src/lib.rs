pub mod config;

// Cargo declares each top-level module that owns configuration.
include!(concat!(env!("OUT_DIR"), "/modules.rs"));
