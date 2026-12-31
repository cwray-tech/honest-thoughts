use laravel::config::Section;

#[derive(Clone, Section)]
pub struct Accounts {
    /// The secret that email addresses are hashed with. Unlike `APP_KEY`, it can never be rotated:
    /// the addresses aren't kept, so they can't be hashed again with another key.
    #[env("EMAIL_HASH_KEY")]
    pub email_hash_key: Option<String>,
}
