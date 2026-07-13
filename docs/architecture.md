# Architecture & Design Decisions

## Principles

Every contract in StellarKit Contracts follows four core principles:

**1. Single Responsibility**
Each contract does one thing well. The escrow contract only does escrow. The splitter only splits. This makes contracts easier to audit, test, and compose.

**2. Storage Isolation**
All storage reads and writes go through `storage.rs` helpers — never directly from `lib.rs`. This keeps the contract logic clean and makes storage keys easy to audit in one place.

**3. Events on Every State Change**
Every function that changes on-chain state emits a Soroban event. This makes it easy to index contract activity through StellarKit API's `/soroban/contract/:id/events` endpoint and build reactive frontends.

**4. Auth Before Everything**
Every state-changing function calls `address.require_auth()` before any logic runs. There are no implicit permissions.

---

## Contract Structure

```
contracts/<name>/
  src/
    lib.rs       ← Public functions only. No storage calls, no business logic leaking out.
    storage.rs   ← All env.storage() calls. One file, easy to audit.
    events.rs    ← All env.events().publish() calls. Consistent naming.
    test.rs      ← Unit tests covering happy path and all error cases.
```

---

## Storage Strategy

All contracts use `instance` storage — storage tied to the contract instance's lifetime. This is appropriate for configuration data that lives as long as the contract does.

Keys are plain string constants defined at the top of `storage.rs`:

```rust
const CONFIG_KEY: &str = "config";
```

---

## Error Handling

Contracts panic with descriptive messages rather than returning Result types. This is the idiomatic Soroban pattern — panics are converted to transaction failures with the message preserved on-chain for debugging.

---

## Integration with StellarKit API

Once deployed, contract state and events can be queried through StellarKit API:

- `GET /soroban/contract/:id` — contract metadata
- `GET /soroban/contract/:id/events` — emitted events (coming soon)

This lets you build frontends that react to contract events without running your own indexer.
