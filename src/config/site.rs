use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Site {
    /// The one-line pitch for search results and link previews of pages without their own.
    #[env(
        "APP_DESCRIPTION",
        default = "Write honestly under a pen name. Readers see your words, never who you are."
    )]
    pub description: String,
}
