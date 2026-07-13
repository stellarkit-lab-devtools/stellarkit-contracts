# Contributing to StellarKit Contracts

Thank you for your interest in contributing! This project is part of the **Stellar Wave Program** — issues tagged with `Stellar Wave` carry Point rewards distributed through [Drips Wave](https://www.drips.network/wave/stellar).

---

## Table of Contents

- [Code of Conduct](#code-of-conduct)
- [How to Contribute](#how-to-contribute)
- [Development Setup](#development-setup)
- [Project Architecture](#project-architecture)
- [Stellar Wave Issues](#stellar-wave-issues)
- [Issue Labels](#issue-labels)
- [Pull Request Guidelines](#pull-request-guidelines)
- [Commit Style](#commit-style)
- [Getting Help](#getting-help)

---

## Code of Conduct

This project follows the [Contributor Covenant](https://www.contributor-covenant.org/). Be respectful, constructive, and collaborative.

---

## How to Contribute

### 1. Find an Issue

- Browse [open issues](../../issues) — look for `good first issue` if you're new to Soroban
- Issues tagged `Stellar Wave` are part of the active Wave sprint and carry Point rewards
- Do **not** start working on an issue until you have been assigned to it

### 2. Apply via Drips Wave (for Wave issues)

If the issue is tagged `Stellar Wave`:
1. Go to [drips.network/wave](https://www.drips.network/wave) and log in with GitHub
2. Find the issue and submit an application
3. Wait to be assigned by a maintainer before writing any code

### 3. Fork & Branch

```bash
git clone https://github.com/stellarkit-lab-devtools/stellarkit-contracts.git
cd stellarkit-contracts
git checkout -b feat/your-feature-name
```

Branch naming:
- `feat/` — new feature or contract function
- `fix/` — bug fix
- `docs/` — documentation only
- `test/` — adding or improving tests
- `refactor/` — cleanup with no behaviour change

---

## Development Setup

### Requirements

| Tool | Version |
|---|---|
| Rust | stable (latest) |
| Stellar CLI | latest |
| cargo | comes with Rust |

### Install Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup target add wasm32-unknown-unknown
```

### Install Stellar CLI

```bash
cargo install --locked stellar-cli --features opt
```

### Build all contracts

```bash
stellar contract build
```

### Run all tests

```bash
cargo test
```

### Run tests for a single contract

```bash
cargo test -p escrow
cargo test -p payment-splitter
cargo test -p token-vesting
```

### Deploy to local sandbox

```bash
stellar contract build
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/escrow.wasm \
  --network local
```

---

## Project Architecture

Each contract follows the same internal structure:

```
contracts/<name>/
  src/
    lib.rs       ← Public contract functions (entry point)
    storage.rs   ← Storage key definitions and helpers
    events.rs    ← Contract event definitions
    test.rs      ← Unit tests using Soroban test framework
  Cargo.toml
```

**Key principle:** Keep contract logic in `lib.rs` lean. Storage access goes through `storage.rs` helpers — never call `env.storage()` directly from `lib.rs`. Events are always emitted for every state-changing function.

---

## Stellar Wave Issues

Issues tagged `Stellar Wave` are part of an active Wave sprint on [Drips Wave](https://www.drips.network/wave/stellar) and carry Point rewards:

- **Trivial** — 100 Points
- **Medium** — 150 Points
- **High** — 200 Points

Rules for Wave issues:
- You must apply via Drips Wave and be assigned before starting work
- Your PR must be merged **before the Wave ends** for points to be awarded
- One contributor per issue — first assigned gets the points

---

## Issue Labels

| Label | Meaning |
|---|---|
| `good first issue` | Well-scoped, beginner-friendly |
| `Stellar Wave` | Active in current Wave sprint, carries Point reward |
| `escrow` | Touches the escrow contract |
| `payment-splitter` | Touches the payment splitter contract |
| `token-vesting` | Touches the token vesting contract |
| `docs` | Documentation only |
| `bug` | Something is broken |
| `enhancement` | New feature or improvement |
| `security` | Security-sensitive — requires extra review |
| `testing` | Adds or improves test coverage |

---

## Pull Request Guidelines

- One issue per PR
- Tests are required for any contract logic change
- Docs must be updated if you change a public function or its behaviour
- PRs touching `security` labelled issues require two maintainer approvals

### PR Description Template

```
## What does this PR do?

## Related Issue
Closes #

## Type of change
- [ ] Bug fix
- [ ] New feature
- [ ] Documentation
- [ ] Refactor

## How was this tested?

## Notes for reviewer
```

---

## Commit Style

We use [Conventional Commits](https://www.conventionalcommits.org/):

```
feat(escrow): add reject function for arbiter
fix(payment-splitter): handle zero-share recipient edge case
docs(token-vesting): add cliff period explanation
test(escrow): add test for double-release prevention
```

---

## Getting Help

- Open a [GitHub Discussion](../../discussions) for questions
- Comment on the issue you are working on
- For Wave questions visit [docs.drips.network/wave](https://docs.drips.network/wave)
