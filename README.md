# Payment Engine

This project implements a synchronous payment engine that streams transactions from a CSV file, processes them chronologically, and writes the final account state as CSV to standard output.

## How to Use

Build the payment engine:

```bash
cargo build
```

Run the payment engine:

```bash
cargo run -- transactions.csv > accounts.csv
```

Run the test suite:

```bash
cargo test
```

Format the source code:

```bash
cargo fmt
```

Lint the source code:

```bash
cargo clippy --all-targets --all-features
```

Run benchmark evaluations:

```bash
cargo bench
```

Inspect the CLI:

```bash
cargo run -- --help
cargo run -- --version
```

## Design

The architecture follows a _Ports and Adapters_ pattern. The domain core defines commands and account mutations without knowledge of CSV or I/O. Thin adapter layers at the input and output boundaries translate between the external CSV format and the internal domain model.

- **CLI:** defines the executable contract.
- **Input Adapter:** deserializes CSV records and maps them to typed domain commands.
- **Domain:** enforces monetary validation, transaction state machines, and account invariants.
- **Output Adapter:** serializes the account snapshot back to CSV.

### Assumptions

The following assumptions have been made:

- **Input Shape:** the input is a four-column CSV with the headers `type`, `client`, `tx`, and `amount`.
- **Empty Amount Field:** _dispute_, _resolve_, and _chargeback_ rows use the same four-column shape and therefore provide an empty `amount` field. A non-empty `amount` on these rows is treated as malformed input.
- **Account Creation:** only _deposit_ transactions may create new accounts.
- **Deposit Disputes:** only _deposit_ transactions may enter the dispute lifecycle.
- **Client Id Match:** the _client_ in _dispute_, _resolve_, and _chargeback_ must match the _client_ in the referenced transaction.
- **Chronological Order:** transactions are processed in file order and are therefore treated as chronological.
- **Account Locked:** once an account has been locked by a _chargeback_, later transactions referencing that account are rejected.
- **Amount Normalization:** amounts are normalized before validation, so values like `1.23000` are accepted as `1.23`.
- **Amount Precision:** amounts must be strictly greater than zero and may not exceed four normalized fractional digits.
- **Invalid Rows:** malformed rows and invalid operations are ignored instead of aborting the whole run.
- **No Persistence:** state is not stored and thus lost once the program exits.
- **Duplicate Rejection:** duplicate transactions are rejected only if the earlier transaction was successfully processed by the engine.

### Invariants

The engine enforces the following invariants:

- **Balance Equation:** `total = available + held` for every account.
- **Encapsulated State:** `available`, `held`, and `locked` may only change through dedicated account operations.
- **Validated Amounts:** transaction amounts entering the domain are always validated _Amount_ values.
- **Unique Transaction Ids:** transaction IDs are globally unique among successfully applied transactions.
- **Atomic Updates:** account balance updates are atomic. Either the full transition succeeds or no state is changed.
- **Chargeback Finality:** a _chargeback_ is terminal for the account lock state in the current run.
- **Checked Arithmetic:** numeric overflow and underflow are always handled explicitly and never silently ignored.

### Structure

- **`src/cli.rs`:** defines the CLI interface via _clap_ derive.
- **`src/main.rs`:** orchestrates the pipeline. Streams records one by one, drops malformed rows, applies valid commands to the engine, and writes the final snapshot to stdout.
- **`src/input/csv.rs`:** the input adapter. Deserializes CSV records with _serde_ and converts them into typed _Command_ values. This is the anti-corruption layer between untrusted input and the domain model.
- **`src/domain/*`:** the domain core. _Amount_ is a validated value object. _Account_ encapsulates balance mutations and lock state. _Engine_ coordinates lookups and state transitions. _Transaction_ stores the minimal history needed for the dispute lifecycle.
- **`src/output/csv.rs`:** the output adapter. Serializes the account snapshot as CSV with the headers `client,available,held,total,locked`.

### Transactions

The following transaction semantics are implemented:

- **Deposit:** creates the account if needed, increases `available`, and stores the transaction. It is ignored if the transaction ID already exists, the account is locked, the amount is invalid, or the arithmetic would overflow.
- **Withdrawal:** decreases `available` and stores the transaction. It is dropped if the account does not exist, the account is locked, funds are insufficient, the amount is invalid, or the transaction ID already exists.
- **Dispute:** looks up the referenced transaction and moves the disputed amount from `available` to `held`. Total funds remain unchanged. It is only valid for previously applied _deposit_ transactions.
- **Resolve:** releases a disputed _deposit_ by moving the amount from `held` back to `available`. Total funds remain unchanged. It is only valid for transactions currently in the disputed state.
- **Chargeback:** finalizes a disputed _deposit_ by removing the held amount from the account and locking the account. This decreases `held` and `total`. It is only valid for transactions currently in the disputed state.

### Errors

The system differentiates between _Fatal Errors_ and _Recoverable Errors_ as follows:

- **Fatal Errors** abort the process. Examples include invalid CLI invocation, unreadable input file, and failure to write the final CSV output.
- **Recoverable Errors** are explicitly handled and do not abort the process. All recoverable errors are typed and located in `src/errors.rs`. Examples include malformed CSV rows, invalid command construction, and duplicate transaction IDs.

## Testing

The payment engine uses a layered testing strategy including **Unit Tests** in source files, covering small invariants, **Integration Tests** in `tests/domain.rs`, `tests/input.rs`, and `tests/output.rs` verifying component behavior and guard conditions, and **End-to-End Test** in `tests/e2e.rs` covering full functionality with a compiled binary. Helper functions are located in `tests/common/mod.rs`.

## Benchmarks

Benchmarks are implemented with Criterion in `benches/matrix.rs`. **engine_mixed** applies a pre-generated stream of typed domain _Command_ values directly to the engine. **pipeline_mixed** runs the full in-process pipeline from CSV ingestion to output printing. Both use a synthetic workload with a repeating 10-record pattern with 4 deposits, 2 withdrawals, 2 disputes, 1 resolve, and 1 chargeback. Benchmarks use `1_000`, `10_000`, and `100_000` sample sizes.

The benchmark results below are achieved on a MacBook Air M4 with 16 GB RAM.

**engine_mixed:**

| Size      | Time               | Throughput              |
| --------- | ------------------ | ----------------------- |
| `1_000`   | `38.426-39.474 µs` | `25.333-26.024 Melem/s` |
| `10_000`  | `391.18-394.03 µs` | `25.378-25.563 Melem/s` |
| `100_000` | `4.5115-4.5753 ms` | `21.856-22.166 Melem/s` |

**pipeline_mixed:**

| Size      | Time               | Throughput              |
| --------- | ------------------ | ----------------------- |
| `1_000`   | `363.12-365.66 µs` | `2.7348-2.7539 Melem/s` |
| `10_000`  | `3.6415-3.7268 ms` | `2.6832-2.7461 Melem/s` |
| `100_000` | `36.551-37.035 ms` | `2.7001-2.7359 Melem/s` |
