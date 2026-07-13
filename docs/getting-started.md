# Getting Started

This guide walks you through setting up your environment, building the contracts, and deploying one to the Stellar Testnet.

---

## Prerequisites

You need two things installed:

**Rust (stable)**
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup target add wasm32-unknown-unknown
```

**Stellar CLI**
```bash
cargo install --locked stellar-cli --features opt
```

Verify both are installed:
```bash
rustc --version
stellar --version
```

---

## Clone and Build

```bash
git clone https://github.com/stellarkit-lab-devtools/stellarkit-contracts.git
cd stellarkit-contracts

# Build all contracts
stellar contract build

# Run all tests
cargo test
```

You should see all tests passing and `.wasm` files generated under `target/wasm32-unknown-unknown/release/`.

---

## Deploy to Testnet

### 1. Generate a testnet identity

```bash
stellar keys generate --global my-key --network testnet
stellar keys address my-key
```

Fund it with friendbot:
```bash
stellar friendbot fund --network testnet $(stellar keys address my-key)
```

### 2. Deploy a contract

```bash
# Example: deploy the escrow contract
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/escrow.wasm \
  --network testnet \
  --source my-key
```

Copy the contract ID from the output — you will need it for the next step.

### 3. Call a contract function

```bash
# Initialize the escrow
stellar contract invoke \
  --id YOUR_CONTRACT_ID \
  --network testnet \
  --source my-key \
  -- \
  initialize \
  --depositor $(stellar keys address my-key) \
  --beneficiary BENEFICIARY_ADDRESS \
  --arbiter ARBITER_ADDRESS \
  --token TOKEN_CONTRACT_ID \
  --amount 1000
```

---

## Next Steps

- Read the [Escrow Contract Guide](./escrow.md)
- Read the [Payment Splitter Guide](./payment-splitter.md)
- Read the [Token Vesting Guide](./token-vesting.md)
- Browse [open issues](https://github.com/stellarkit-lab-devtools/stellarkit-contracts/issues) to contribute
