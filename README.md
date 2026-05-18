# WaveGovernor — Decentralized Issue Scoping

A DAO-governed scoping contract where maintainers vote on how many Points a specific GitHub issue should be worth before the Sprint begins.

## Concept

During the **Scoping Phase**, maintainers identify issues and assign points based on complexity. WaveGovernor decentralizes this process, preventing a single maintainer from under-scoping or over-scoping tasks.

## API

| Method | Description | Auth |
|---|---|---|
| `new(owner)` | Create governor with owner as first maintainer | — |
| `propose_issue(proposer, issue_id, duration, now)` | Propose a GitHub issue for scoping (min 1h duration) | maintainer |
| `vote_on_complexity(voter, index, points, now)` | Cast a point estimate (1–100) | maintainer |
| `finalize_scoping(caller, index, now)` | Close voting, compute median, assign points | owner |
| `expire_proposal(caller, index, now)` | Mark proposal expired | owner |
| `add_maintainer(caller, m)` / `remove_maintainer(caller, m)` | Manage voter set | owner |
| `get_proposal(index)`, `get_active_proposals(now)`, `get_finalized_proposals()` | View functions | anyone |

## Production Tooling

- **CI**: GitHub Actions — format, clippy, build, test, cargo-deny
- **Linting**: `clippy.toml` with pedantic lints, `rustfmt.toml` for consistent style
- **Security**: `deny.toml` for dependency auditing (licenses, advisories, bans)
- **Release builds**: LTO, single codegen unit, symbol stripping, abort-on-panic

## Quick Start

```bash
cd WaveGovernor
cargo test                    # run tests
cargo clippy -- -D warnings   # lint
cargo build --release         # production build
```
