//! `perf-core`: the one measuring engine of the performance center (see docs/PERFORMANCE_SYSTEM.md).
//! `metric` defines the readings and their JSON form, `measure` reads them from Windows, `compare` puts a baseline
//! against a later snapshot, `store` keeps the files under `%ProgramData%\WinForge\perf\`, `profile` holds the
//! seven profiles and their settings, `trigger` the optional automatic switching between them.
pub mod compare;
pub mod measure;
pub mod metric;
pub mod profile;
pub mod store;
pub mod trigger;
