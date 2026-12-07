//! LGPD (Lei Geral de Proteção de Dados, Brazil) core for Laravel for Rust, on the
//! [`laravel_rust_privacy`] engine: the LGPD data categories and legal bases, typed on each
//! personal data column, and a provider that keys hashing with `LGPD_HASH_KEY`.
//!
//! Inventory, export, anonymization, retention, the audit log, the consent ledger and
//! k-anonymity are the engine's: use them through [`privacy`].

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

pub use laravel_rust_privacy as privacy;
pub use laravel_rust_privacy::{Field, ModelSpec, Strategy};

/// Personal data category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DataCategory {
    /// LGPD art. 5, I.
    Personal,
    /// LGPD art. 5, II: racial/ethnic origin, religion, politics, union membership, health, sex
    /// life, genetic or biometric data.
    Sensitive,
}

impl DataCategory {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Personal => "personal",
            Self::Sensitive => "sensitive",
        }
    }
}

/// Legal basis for processing (LGPD art. 7; sensitive data follows art. 11).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LegalBasis {
    Consent,
    LegalObligation,
    PublicPolicy,
    Research,
    Contract,
    ExerciseOfRights,
    LifeProtection,
    HealthProtection,
    LegitimateInterest,
    CreditProtection,
    /// Art. 11, II, g: sensitive data only.
    FraudPrevention,
}

impl LegalBasis {
    pub const ALL: [Self; 11] = [
        Self::Consent,
        Self::LegalObligation,
        Self::PublicPolicy,
        Self::Research,
        Self::Contract,
        Self::ExerciseOfRights,
        Self::LifeProtection,
        Self::HealthProtection,
        Self::LegitimateInterest,
        Self::CreditProtection,
        Self::FraudPrevention,
    ];

    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Consent => "consent",
            Self::LegalObligation => "legal_obligation",
            Self::PublicPolicy => "public_policy",
            Self::Research => "research",
            Self::Contract => "contract",
            Self::ExerciseOfRights => "exercise_of_rights",
            Self::LifeProtection => "life_protection",
            Self::HealthProtection => "health_protection",
            Self::LegitimateInterest => "legitimate_interest",
            Self::CreditProtection => "credit_protection",
            Self::FraudPrevention => "fraud_prevention",
        }
    }

    /// The article and item of the law, such as `art. 7, V`.
    #[must_use]
    pub fn article(self) -> &'static str {
        match self {
            Self::Consent => "art. 7, I",
            Self::LegalObligation => "art. 7, II",
            Self::PublicPolicy => "art. 7, III",
            Self::Research => "art. 7, IV",
            Self::Contract => "art. 7, V",
            Self::ExerciseOfRights => "art. 7, VI",
            Self::LifeProtection => "art. 7, VII",
            Self::HealthProtection => "art. 7, VIII",
            Self::LegitimateInterest => "art. 7, IX",
            Self::CreditProtection => "art. 7, X",
            Self::FraudPrevention => "art. 11, II, g",
        }
    }

    /// The basis named `value` (as [`as_str`](Self::as_str) writes it).
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|basis| basis.as_str() == value)
    }
}

/// LGPD details on a privacy [`Field`]: they show in the inventory (`privacy:inventory`).
pub trait LgpdField {
    /// `category`: personal (default when unset) or sensitive.
    #[must_use]
    fn category(self, category: DataCategory) -> Self;
    /// `legal_basis`.
    #[must_use]
    fn legal_basis(self, basis: LegalBasis) -> Self;
    /// `purpose`: why the column is processed.
    #[must_use]
    fn purpose(self, purpose: &str) -> Self;
}

impl LgpdField for Field {
    fn category(self, category: DataCategory) -> Self {
        self.detail("category", category.as_str())
    }

    fn legal_basis(self, basis: LegalBasis) -> Self {
        self.detail("legal_basis", basis.as_str())
    }

    fn purpose(self, purpose: &str) -> Self {
        self.detail("purpose", purpose)
    }
}

/// The privacy engine's provider, with the hash key from `LGPD_HASH_KEY` (then
/// `PRIVACY_HASH_KEY`, then `APP_KEY`). Register it instead of `PrivacyServiceProvider`.
#[derive(Debug, Clone, Default)]
pub struct LgpdServiceProvider {
    privacy: privacy::PrivacyServiceProvider,
}

impl LgpdServiceProvider {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn model(mut self, model: ModelSpec) -> Self {
        self.privacy = self.privacy.model(model);
        self
    }

    /// A consent purpose, as on `PrivacyServiceProvider`.
    #[must_use]
    pub fn purpose(mut self, name: impl Into<String>, purpose: privacy::Purpose) -> Self {
        self.privacy = self.privacy.purpose(name, purpose);
        self
    }
}

impl ServiceProvider for LgpdServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        self.privacy.config(config, env);
        if let Some(key) = env
            .get::<String>("LGPD_HASH_KEY")
            .filter(|key| !key.is_empty())
        {
            let mut privacy = config.section::<privacy::PrivacyConfig>().clone();
            privacy.hash_key = key;
            config.set(privacy);
        }
    }

    fn register(&self, app: &mut Registrar) {
        self.privacy.register(app);
    }
}
