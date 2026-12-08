//! Operating system adapters for C-Connect (Windows, Linux, macOS, and shared platform utilities).
//!
//! This is the only crate in the workspace permitted to use `unsafe` code, strictly isolated
//! at OS FFI boundaries with `// SAFETY:` documentation and RAII wrappers.

pub mod common;
