<div align="center">
  <picture>
    <source media="(prefers-color-scheme: light)" srcset="assets/logo-light.svg" />
    <img src="assets/logo.svg" width="180" alt="FOX QuantumVault logo: a small square inside an orange one" />
  </picture>
  <h1>FOX QuantumVault</h1>
  <p><em>Safe-Share policy preview for fictional data.</em></p>

  [Built with FOX Framework](https://github.com/Sabiniano-Technology-Public/FOX-Framework-Public) · [Sabiniano Technology](https://sabiniano.tech/) · [Connect with Shiy](https://links.sabiniano.tech/)

</div>

Can a tool learn why an upload failed without receiving the account, host or credential? This Rust demonstration compares ten requests. One receives a two-field local summary after simulated review. The other nine receive no record fields.

This is a policy experiment. It does not encrypt or store files, provide a password manager or implement post-quantum cryptography. Never use it to protect real data.

## Open the demo

Download [demo.html](demo.html) using GitHub's download button and open the saved file in your browser. Expand each example to compare decisions. The page uses precomputed Rust results, built-in browser controls and inline styles. No account, server or scripts are required.

## Run the code

From this directory with Rust 1.85 or newer, use the commands below. This crate has no third-party Rust dependencies.

```sh
cargo test --locked --offline
cargo run --locked --offline -- demo
cargo run --locked --offline -- scenario reviewed
cargo run --locked --offline -- demo --html > review.local.html
```

The reviewed fixture returns this JSON.

```json
{"schema":"qvault.demo.v1","synthetic":true,"scenario":"reviewed","outcome":"summary_only","external_sharing":false,"summary":{"build":482,"timeout_seconds":30}}
```

Try the second read using `cargo run --locked --offline -- scenario replay`. The scenario performs both reads in one process and reports the second one. An expected denial returns exit code 2.

| Scenario | Simulated condition | Result |
| --- | --- | --- |
| `unreviewed` | A handle is present without approval | Deny |
| `reviewed` | The approved mock tool requests its first read | Return build and timeout only |
| `wrong-origin` | Origin does not match | Deny |
| `wrong-tool` | Request for the original instead of the summary | Deny |
| `wrong-handle` | Another record is requested | Deny |
| `redirect` | An additional destination is requested | Deny |
| `extra-text` | A request includes arbitrary instructions | Deny |
| `expired` | Simulated time reaches the deadline | Deny |
| `revoked` | The mock reviewer has withdrawn access | Deny |
| `replay` | A second read is attempted | Deny |

`demo` prints a JSON array. `demo --html` produces the standalone page. A completed demo or permitted simulated read exits 0. A denied scenario exits 2. Invalid arguments exit 64 and output errors exit 1. Every response withholds external sharing.

## What this tests

[The Rust model](src/lib.rs) selects the numeric build and timeout from a typed fixture and drops the other fields. A reviewed snapshot is fixed in memory. Requests can refer to that snapshot through a mock handle and one named operation. The model rejects extra text without trying to understand it. [Output tests](tests/cli.rs) check exact responses and the complete HTML file.

All scenario controls are simulated, including review, identity, expiry and revocation. The handle is a public test identifier. This is neither authentication nor a secure access token. No state persists across runs. There is no arbitrary input scanner, live tool connection, AI integration, network request or credential broker. Independent review, production threat modeling, recovery tests and a separate security design would be needed before handling real records.

## License

The synthetic demonstration in this directory is available under the [MIT license](LICENSE). See [scope and provenance](NOTICE.md) for the materials covered.
