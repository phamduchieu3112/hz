# ADR-0005 Retain deletion markers in SQLite schema 10

- **Status** proposed
- **Date** 2026-12-25

## Context

Replayed history can restore a locally deleted message. Upstream 20101c3 uses
deletion markers. Gia Lô already uses schema 9 for canonical group identity.

## Decision

Apply the existing group migration first. Create deleted_messages keyed by
thread_id and msg_id in the version transaction. Keep identifiers and deletion
time only. Reject replayed rows before insertion. Serialize writes through
the worker and keep the FTS5 search index rebuildable with a LIKE fallback.

## Consequences

Opening a version 9 file creates a consistent .bak-v9 snapshot before migration.
Only the new application opens schema 10. To roll back, stop all writers,
archive the new database and its WAL and SHM files together, then restore
a copy of the matching version 9 snapshot under its original filename for
0.1.10. Keep later writes separately. Never lower user_version in place.

Coverage lives in tests/fts_search_regressions.rs, tests/d1_source_of_truth_regressions.rs
and tests/canonical_group_id_regressions.rs.