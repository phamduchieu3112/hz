# Architecture Decision Records

One file per decision: `NNNN-<kebab-name>.md`, numbered from `0001`, never renumbered.

## Template

```markdown
# ADR-0001: <Decision title>

- **Status:** proposed | accepted | superseded by ADR-NNNN | deprecated
- **Date:** YYYY-MM-DD
- **Deciders:** <names/roles>

## Context

Forces at play, constraints, evidence (capture note, upstream behaviour).

## Decision

What we will do, in one paragraph, present tense.

## Consequences

- Positive:
- Negative:
- Follow-ups:

## Alternatives Considered

| Option | Why rejected |
| :--- | :--- |
```

## Index

| ADR | Title | Status |
| :--- | :--- | :--- |
| [0001](0001-history-sync.md) | History Sync | accepted |
| [0002](0002-self-updater.md) | Self-Updater & `latest.json` | accepted |
| [0002-b](0002-zalo-desktop-backup-v2.md) | Zalo Desktop Backup V2 | accepted |
| [0003](0003-changelog-policy.md) | Changelog & Release Notes Policy | accepted |
| [0004](0004-pure-rust-sync-v2-crypto.md) | Pure-Rust Sync V2 Cryptography | accepted |
| [0005](0005-message-deletion.md) | Deletion markers in schema 10 | proposed |

Related domain language lives in [`/GLOSSARY.md`](../../GLOSSARY.md).
