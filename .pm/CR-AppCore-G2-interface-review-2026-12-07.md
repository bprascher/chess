# SA review — Core public error cause types

**Task:** read-only architecture review of B23 task `.204.3`  
**Date:** 2026-12-07  
**Result:** interface gap; no source or Beads edits

IFP-APP-06 (§4.7.1) says the curated root `pub use` list is exact and lists `OpenError`, but not the cause types required by §11.10.1. Section 11.10.1 specifies the cause variants, but not Rust type names. Rust needs named field types for these typed variants. Adding and exporting `StoreUnavailableCause` and `BackupFailureCause` would add public root entries outside the current exact table.

**Recommendation:** Prepare a small change request to name the two causes and add them to IFP-APP-06, then obtain human approval before exporting them. This is a consumer-visible interface change, not a code-only implementation choice. BuildInfo is less blocking: its `protocol_version: u32` is already specified; population can wait for the later protocol constant with no stub.

**Confidence:** High. **Not analyzed:** downstream consumer compilation or implementation details.
