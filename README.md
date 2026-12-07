![Laravel Rust LGPD](banners/laravel-rust-lgpd.png)

# Laravel Rust LGPD

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-lgpd?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-lgpd/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-lgpd/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-lgpd/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-lgpd?style=flat-square)](LICENSE.md)

LGPD (Lei Geral de Proteção de Dados, Brazil's data protection law) core for [Laravel for Rust](https://laravel.com/rust): the LGPD data categories (art. 5) and legal bases (art. 7 and 11), typed on each personal data column, on top of the [laravel-rust-privacy](https://github.com/jeffersongoncalves/laravel-rust-privacy) engine (inventory, export, anonymization, retention, audit log, consent ledger, k-anonymity).

Rust port of [jeffersongoncalves/laravel-lgpd](https://github.com/jeffersongoncalves/laravel-lgpd).

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
laravel-rust-lgpd = { git = "https://github.com/jeffersongoncalves/laravel-rust-lgpd" }
```

Register `LgpdServiceProvider` instead of `PrivacyServiceProvider`: it is the same provider (models, purposes, the `privacy_*` migrations and `privacy:*` commands), keyed with `LGPD_HASH_KEY`.

```rust
use laravel_rust_lgpd::{DataCategory, Field, LegalBasis, LgpdField, LgpdServiceProvider, ModelSpec, Strategy};

Application::configure()
    .with_providers(|providers| {
        providers.add(
            LgpdServiceProvider::new().model(
                ModelSpec::new("Customer", "customers")
                    .field(
                        Field::new("cpf")
                            .anonymize(Strategy::Hash)
                            .legal_basis(LegalBasis::Contract)
                            .purpose("billing"),
                    )
                    .field(
                        Field::new("health_notes")
                            .category(DataCategory::Sensitive)
                            .legal_basis(LegalBasis::HealthProtection),
                    ),
            ),
        );
    })
```

| Env | Default | |
|---|---|---|
| `LGPD_HASH_KEY` | `PRIVACY_HASH_KEY`, then `APP_KEY` | Key of the `Hash` strategy's HMAC-SHA256 |

## Usage

The category, legal basis and purpose land in the inventory (`privacy:inventory`); everything else is the engine's:

```rust
use laravel_rust_lgpd::privacy;

privacy::inventory();                              // one row per column, with category/legal_basis/purpose
privacy::export("Customer", 1_i64).await?;         // access / portability request (art. 18, II and V)
privacy::anonymize("Customer", 1_i64).await?;      // erasure (art. 18, VI), tombstoned and audited

LegalBasis::Contract.article();                    // "art. 7, V"
LegalBasis::parse("legitimate_interest");          // Some(LegalBasis::LegitimateInterest)
```

Errors come back as `laravel::Result` (unknown model, missing record, no hash key, query errors).

Differences from the PHP package: columns are declared on a `ModelSpec` (no `#[PersonalData]` attribute or model trait), the anonymize strategies are the engine's `Strategy`, and the `Generalize` helpers and k-anonymity are `privacy::Quasi` / `privacy::k_anonymity`.

## Testing

```bash
cargo test
```

On Windows, run the database tests in Docker (`rust:1`); SQLite paths on `D:\` trip the test database.

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
