# Solana Escrow Smart Contract

![Rust](https://img.shields.io/badge/Rust-1.96-orange?logo=rust)
![Solana](https://img.shields.io/badge/Solana-2.x-9945FF?logo=solana)
![Anchor](https://img.shields.io/badge/Anchor-0.31.1-blue)
![Tests](https://img.shields.io/badge/Tests-4%20Passing-brightgreen)
![License](https://img.shields.io/badge/License-MIT-green)

A decentralized escrow application built with the Anchor framework on Solana. The program enables two parties to exchange SPL tokens without requiring trust in a third party. Tokens are securely held in a Program Derived Address (PDA)-controlled vault until the trade is completed or canceled.

---

## Overview

This project implements a simple token-for-token escrow.

**Maker (Alice)** creates an escrow offer by depositing Token A into a vault and specifying:

- the token she is offering
- the amount offered
- the token she wants in return
- the amount requested

**Taker (Bob)** accepts the offer by transferring the requested Token B to the maker. Once payment is received, the escrow program releases the vault's Token A to the taker.

If no one accepts the offer, the maker can cancel the escrow and recover the deposited tokens.

All operations occur on-chain without requiring either party to trust the other.

---

## Getting Started

### Prerequisites

Before running the project, install:

- Rust
- Solana CLI
- Anchor CLI (0.31)
- Node.js (v18 or later recommended)
- Yarn

Verify your installation:

```bash
rustc --version
solana --version
anchor --version
node --version
yarn --version
```

---

### Install Dependencies

```bash
yarn install
```

---

### Configure Solana

Set the Solana cluster to your preferred network (localnet or devnet).

For local development:

```bash
solana config set --url localhost
```

For Devnet:

```bash
solana config set --url devnet
```

If using localnet, start the validator:

```bash
solana-test-validator
```

Create a wallet if needed:

```bash
solana-keygen new
```

Fund your wallet:

Localnet:

```bash
solana airdrop 10
```

Devnet:

```bash
solana airdrop 2
```

---

### Build the Program

```bash
anchor build
```

---

### Run the Tests

```bash
anchor test
```

A successful test run should finish with four passing integration tests:

- Make creates the escrow and deposits the offered tokens into the vault.
- Cancel returns the tokens and closes the vault and escrow accounts.
- Take completes the token exchange and closes the accounts.
- A second attempt to take the completed escrow fails.

---

## Test Results

The project passes all integration tests using `anchor test`.

![Anchor Test Results](images/anchor-test-results.png)

The test suite automatically:

- Creates test token mints
- Creates token accounts
- Mints test tokens
- Creates an escrow
- Executes the token swap
- Tests escrow cancellation
- Verifies account cleanup

---

## Escrow Workflow

### 1. Make

The maker:

- Creates an Escrow PDA
- Creates a PDA-controlled vault
- Deposits the offered tokens into the vault
- Stores the escrow information on-chain

```
Maker
   │
Deposit Token A
   │
   ▼
Vault (PDA)
```

---

### 2. Take

The taker accepts the escrow offer.

The program performs two secure token transfers:

- Token B → Maker
- Token A → Taker

After both transfers succeed:

- Vault closes
- Escrow account closes

```
Taker ─────► Maker
 Token B

Vault ─────► Taker
 Token A

Vault Closed
Escrow Closed
```

---

### 3. Cancel

If the escrow has not been accepted, the maker may cancel it.

The program:

- Returns the offered tokens to the maker
- Closes the vault
- Closes the escrow account

```
Vault ─────► Maker
 Token A

Vault Closed
Escrow Closed
```

---

## Project Structure

```
escrow_project/
│
├── Anchor.toml
│   └── Anchor project configuration.
│       Defines the program, cluster, wallet, and test command.
│
├── Cargo.toml
│   └── Rust workspace configuration.
│       Tells Cargo which Rust programs belong to this Anchor project.
│
├── package.json
│   └── Node.js project configuration.
│       Contains the TypeScript testing dependencies and scripts.
│
├── tsconfig.json
│   └── TypeScript compiler configuration.
│       Controls how the TypeScript test code is compiled and executed.
│
├── README.md
│   └── Project documentation.
│       Explains the escrow workflow, setup, testing, and technologies.
│
├── LICENSE
│   └── Defines how other people may use, modify, and distribute the project.
│
├── programs/
│   │
│   └── escrow_project/
│       │
│       ├── Cargo.toml
│       │   └── Rust configuration for the escrow program itself.
│       │       Contains Anchor and Solana dependencies and program features.
│       │
│       └── src/
│           │
│           ├── lib.rs
│           │   └── Main entry point for the Anchor program.
│           │       Acts primarily as a router:
│           │
│           │       make()   → make_handler()
│           │       take()   → take_handler()
│           │       cancel() → cancel_handler()
│           │
│           │       It also contains the program ID and declares
│           │       the program's modules.
│           │
│           ├── errors.rs
│           │   └── Defines custom errors for the escrow program.
│           │
│           │       Examples:
│           │       • InsufficientFunds
│           │       • InvalidMint
│           │       • InvalidMaker
│           │
│           ├── instructions/
│           │   │
│           │   ├── mod.rs
│           │   │   └── Exposes the instruction modules so they can
│           │   │       be used by the rest of the program.
│           │   │
│           │   ├── make.rs
│           │   │   └── Creates a new escrow offer.
│           │   │
│           │   │       • Creates the Escrow PDA
│           │   │       • Creates the token vault
│           │   │       • Stores the trade terms
│           │   │       • Transfers the maker's offered tokens
│           │   │         into the vault
│           │   │
│           │   │       Token flow:
│           │   │
│           │   │       Maker ── Token A ──► Vault
│           │   │
│           │   ├── take.rs
│           │   │   └── Completes an escrow trade.
│           │   │
│           │   │       • Taker pays the maker
│           │   │       • Vault releases tokens to the taker
│           │   │       • Vault closes
│           │   │       • Escrow account closes
│           │   │
│           │   │       Token flow:
│           │   │
│           │   │       Taker ── Token B ──► Maker
│           │   │       Vault ── Token A ──► Taker
│           │   │
│           │   └── cancel.rs
│           │       └── Cancels an escrow that has not been taken.
│           │
│           │           • Returns the offered tokens to the maker
│           │           • Closes the vault
│           │           • Closes the escrow account
│           │
│           │           Token flow:
│           │
│           │           Vault ── Token A ──► Maker
│           │
│           └── state/
│               │
│               ├── mod.rs
│               │   └── Exposes the escrow state module to the
│               │       rest of the program.
│               │
│               └── escrow.rs
│                   └── Defines the Escrow account stored on-chain.
│
│                       The Escrow PDA stores:
│
│                       • maker
│                       • offered mint
│                       • requested mint
│                       • offered amount
│                       • requested amount
│                       • vault address
│                       • PDA bump
│                       • escrow ID
│
│                       Important:
│                       The Escrow PDA stores the trade DATA.
│                       The vault stores the actual TOKENS.
│
└── tests/
    │
    └── escrow_project.ts
        └── TypeScript integration tests for the entire program.

            Creates temporary wallets, token mints, token
            accounts, PDAs, and test tokens.

            Test 1 — make()
            • Creates escrow
            • Creates vault
            • Deposits offered tokens
            • Verifies escrow state

            Test 2 — cancel()
            • Returns tokens to maker
            • Verifies vault closes
            • Verifies escrow closes

            Test 3 — take()
            • Taker pays maker
            • Vault pays taker
            • Verifies balances
            • Verifies accounts close

            Test 4 — double take
            • Attempts to take an already completed escrow
            • Verifies the second transaction fails


CORE PROGRAM:

                  CLIENT / TEST
             tests/escrow_project.ts
                       │
                       │ calls
                       ▼
                    lib.rs
                 PROGRAM ROUTER
                       │
          ┌────────────┼────────────┐
          │            │            │
        make()       take()      cancel()
          │            │            │
          ▼            ▼            ▼
       make.rs       take.rs     cancel.rs
          │            │            │
          └────────────┼────────────┘
                       │
                       │ reads/writes
                       ▼
                 state/escrow.rs
                       │
                       ▼
                  ESCROW PDA
                 (trade data)
                       │
                       │ authority for
                       ▼
                 TOKEN VAULT
                (actual tokens)
                       │
                       │ CPI calls
                       ▼
                SPL Token Program

NOTE:
escrow.rs
    │
    └── "What information does an escrow store?"

errors.rs
    │
    └── "What custom errors can the escrow program return?"
```

---

## Technical Concepts

This project demonstrates:

- Solana program development
- Program Derived Addresses (PDAs)
- PDA signer seeds
- PDA-controlled token vaults
- Associated Token Accounts (ATAs)
- Cross Program Invocation (CPI)
- SPL Token transfers
- Secure token transfers using `transfer_checked`
- Token account closure using `close_account`
- Account validation with Anchor constraints
- On-chain state management
- Integration testing with Anchor and TypeScript

---

## Escrow State

The Escrow PDA stores:

- Maker public key
- Offered token mint
- Requested token mint
- Offered amount
- Requested amount
- Vault address
- PDA bump
- Escrow ID

---

## Tests

The integration test suite verifies:

- ✅ Make creates the escrow and deposits tokens into the vault
- ✅ Cancel refunds the maker and closes the escrow
- ✅ Take completes the token swap and closes the escrow
- ✅ Double take fails after escrow completion

---

## Technologies

- Rust
- Solana
- Anchor 0.31
- SPL Token Program
- Associated Token Account Program
- TypeScript
- Mocha
- Chai
- Yarn

---

## Skills Demonstrated

- Smart contract development
- Token program integration
- PDA design
- Secure escrow implementation
- State management
- CPI programming
- Integration testing
- Blockchain application development

---

## Future Enhancements

Possible improvements include:

- Partial fills
- Escrow expiration timestamps
- Support for Token-2022
- Marketplace integration
- Frontend using React
- Wallet Adapter integration
- Dispute resolution workflow

---

## License

This project was developed as part of the Encode Club Solana Bootcamp for educational purposes.
