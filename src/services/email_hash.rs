use argon2::{Algorithm, Argon2, Params, Version};
use laravel::validation::{Field, RuleError, ValidationRule};
use tokio::sync::Semaphore;

use crate::config::accounts::Accounts;
use crate::models::User;

const MIN_KEY_LENGTH: usize = 32;

/// Shared by every address, because an account is found by its hash. The secret key protects the
/// hashes instead...
const SALT: &[u8] = b"unsign.email-hash.v1";

/// Each hash fills 19 MiB of memory, and visitors can ask for as many as they like, so the rest wait
/// their turn...
static TURNS: Semaphore = Semaphore::const_new(4);

#[derive(Debug, thiserror::Error)]
pub enum EmailHashError {
    #[error("set EMAIL_HASH_KEY to at least {MIN_KEY_LENGTH} random characters, and never change it")]
    MissingKey,
    #[error("the email address could not be hashed: {0}")]
    Argon2(argon2::Error),
}

/// The one-way hash that an account keeps instead of its email address. It is slow on purpose, so
/// that even someone with the key can't quickly try long lists of addresses.
pub async fn make(email: &str) -> laravel::Result<String> {
    let key = laravel::config()
        .section::<Accounts>()
        .email_hash_key
        .clone()
        .filter(|key| key.len() >= MIN_KEY_LENGTH)
        .ok_or(EmailHashError::MissingKey)?;
    let email = email.trim().to_lowercase();

    let turn = TURNS.acquire().await?;

    Ok(tokio::task::spawn_blocking(move || {
        // Held here, because the hashing goes on when the visitor disconnects...
        let _turn = turn;

        hash(&email, &key)
    })
    .await??)
}

fn hash(email: &str, key: &str) -> Result<String, EmailHashError> {
    let mut hash = [0; 32];

    Argon2::new_with_secret(key.as_bytes(), Algorithm::Argon2id, Version::V0x13, Params::DEFAULT)
        .and_then(|argon2| argon2.hash_password_into(email.as_bytes(), SALT, &mut hash))
        .map_err(EmailHashError::Argon2)?;

    Ok(hash.iter().map(|byte| format!("{byte:02x}")).collect())
}

/// Refuses an email address that another account uses.
#[derive(Default)]
pub struct UnusedEmail {
    owner_id: Option<i64>,
}

impl UnusedEmail {
    pub fn except(owner: &User) -> Self {
        Self {
            owner_id: Some(owner.id),
        }
    }
}

impl ValidationRule for UnusedEmail {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(email) = field.value.and_then(|value| value.as_str()) else {
            return Ok(());
        };
        let mut accounts = User::query().filter(User::email_hash.eq(make(email).await?));

        if let Some(owner_id) = self.owner_id {
            accounts = accounts.filter(User::id.ne(owner_id));
        }
        if accounts.exists().await? {
            return Err(field.reject("The :attribute has already been taken."));
        }

        Ok(())
    }
}
