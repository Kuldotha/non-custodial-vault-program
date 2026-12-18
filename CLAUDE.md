# vault-program — folder map

The non-custodial, multi-mint vault (id `VAULTrDSU…`, same on mainnet and devnet) that holds every
balance the games move. Native Rust on `solana-program`, no framework; the wire is Anchor-compatible.
Public repo, Apache-2.0.

## Where things live
- `programs/vault/src/entrypoint.rs` — program id and entrypoint.
- `programs/vault/src/instruction.rs` — wire discriminators (`sha256("global:<name>")[..8]`) and dispatch.
- `programs/vault/src/instructions/` — one file per instruction: `deposit`, `withdraw`, `settle`, `create_receipt`, `settle_receipt`, `reap_receipt`, `open_wallet_ledger`, `open_pda_ledger`, `grow_pda_ledger`, `close_ledger`, `delegation`, `privacy`, `session`, `initialize_vault`.
- `programs/vault/src/state/` — `ledger.rs` (layout, slots), `receipt.rs`, `session.rs` (session store).
- `programs/vault/src/utils/` — `account.rs` (ledger creation and growth), `pda.rs` (PDA and member-program proof), `permission.rs`, `reserve.rs`, `spl.rs`, `sponsor.rs` (an open receipt holds the sponsor ledger's lamports; a ledger below its rent minimum may not sponsor).
- `programs/vault/tests/` — Mollusk tests: `settle.rs`, `session.rs`, `close.rs`, `caller.rs`; `close_devnet.rs` is ignored and needs `DEVNET_STATE` dumps.
- `vault-client/` — Kotlin Multiplatform client (`VaultPda`, `VaultIx`, ledger and session decoders). Not Rust.
- `dev-tools/vault-tool.html` — a single-file dev tool.
- `vault-idl.json` — Anchor-style IDL of the wire. It does not carry the Token-2022 wire.
- `vault-program-spec.md` — long-form design notes. `README.md` — the four movement rules, instructions, receipts, privacy.

## Entry points
- Program: `process_instruction` in `programs/vault/src/entrypoint.rs` → `instruction::dispatch`.
- No cli in this repo. Operational `scripts/` are deliberately unpublished (`.gitignore`).
- Cargo workspace over `programs/*`. The README documents no build or test command.
- No devnet feature flag: the only feature is `no-entrypoint`.

## Invariants
- The vault stays generic. Never add game- or arcade-specific features; those live in the game programs.
- The four movement rules in `README.md` ("The shape of it") must hold. Read them before touching any money path.
- Arguments are parsed with Borsh `try_from_slice`, which rejects trailing bytes.
- Account layouts stay byte-identical to their Anchor equivalents; discriminators never change.
- Direct lamport writes come after the last CPI (the runtime checks balances at each CPI).
- Never take a CPI target's program id from a caller-supplied account; use the pinned constant.
- 200k compute units is the hard limit. Never raise it.
- After `cargo build-sbf`, grep the output for `Stack offset` (it prints an error but exits 0).
- The repo is public: no keys, no deployment state, no private RPC urls. Keys live in `~/keys`.
- `main` is the development line.

## Never read
- `Cargo.lock`
- `target/`, `node_modules/`, `.idea/` (untracked)
- `vault-idl.json` (44 KB catalog; grep it instead)
