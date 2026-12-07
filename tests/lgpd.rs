use laravel::config::Env;
use laravel::db::{self, values};
use laravel::testing::prelude::*;
use laravel_rust_lgpd::{
    DataCategory, Field, LegalBasis, LgpdField, LgpdServiceProvider, ModelSpec, Strategy, privacy,
};

fn app(hash_key: &'static str) -> Application {
    Application::configure()
        .replace_env(Env::from_iter([
            ("APP_ENV", "testing"),
            (
                "APP_KEY",
                "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
            ),
            ("SESSION_DRIVER", "memory"),
            ("DB_CONNECTION", "primary"),
            ("DATABASE_URL", "sqlite::memory:"),
            ("LGPD_HASH_KEY", hash_key),
        ]))
        .with_providers(|providers| {
            providers.add(
                LgpdServiceProvider::new().model(
                    ModelSpec::new("Customer", "customers")
                        .field(
                            Field::new("cpf")
                                .anonymize(Strategy::Hash)
                                .category(DataCategory::Personal)
                                .legal_basis(LegalBasis::Contract)
                                .purpose("billing"),
                        )
                        .field(
                            Field::new("health_notes")
                                .category(DataCategory::Sensitive)
                                .legal_basis(LegalBasis::FraudPrevention),
                        ),
                ),
            );
        })
        .refresh_database()
        .create()
}

#[test]
fn legal_bases_round_trip() {
    for basis in LegalBasis::ALL {
        assert_eq!(LegalBasis::parse(basis.as_str()), Some(basis));
    }
    assert_eq!(LegalBasis::Contract.article(), "art. 7, V");
    assert_eq!(LegalBasis::FraudPrevention.article(), "art. 11, II, g");
    assert_eq!(LegalBasis::parse("whatever"), None);
}

#[tokio::test]
async fn declares_lgpd_details_and_hashes_with_the_lgpd_key() {
    app("lgpd-secret")
        .scope(async || {
            let rows = privacy::inventory();
            assert_eq!(rows.len(), 2);
            assert_eq!(rows[0]["category"], "personal");
            assert_eq!(rows[0]["legal_basis"], "contract");
            assert_eq!(rows[0]["purpose"], "billing");
            assert_eq!(rows[1]["category"], "sensitive");
            assert_eq!(
                laravel::config::config()
                    .section::<privacy::PrivacyConfig>()
                    .hash_key,
                "lgpd-secret"
            );

            db::default_connection()?
                .schema()
                .create("customers", |table| {
                    table.id();
                    table.string("cpf").nullable();
                    table.text("health_notes").nullable();
                    table.timestamps();
                })
                .await?;
            db::table("customers")
                .insert(values! { cpf: "123.456.789-09", health_notes: Some("asthma") })
                .await?;
            let erased = privacy::anonymize("Customer", 1_i64).await?;
            assert_eq!(erased, ["cpf", "health_notes"]);
            let row = privacy::export("Customer", 1_i64).await?.unwrap();
            let expected =
                privacy::Strategy::Hash.apply(&serde_json::json!("123.456.789-09"), "lgpd-secret");
            assert_eq!(row["cpf"], expected);
            assert!(row["health_notes"].is_null());
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}
