//! Community and project links (shown in Help ▸, the About dialog, the start screen and the
//! header's Discord button).

pub const APP_NAME: &str = "Kinetiq";
pub const APP_SLUG: &str = "effectcraft";
// Kinetiq: no website/community yet. Until Smith has one these point at the open-source upstream
// (credit + docs). Change them here in ONE place when kinetiq's site exists.
pub const DISCORD: &str = "https://github.com/storytold/effectcraft/discussions";
pub const WEBSITE: &str = "https://github.com/storytold/effectcraft";
pub const APP_PAGE: &str = "https://github.com/storytold/effectcraft";
pub const GITHUB: &str = "https://github.com/storytold/effectcraft";
pub const ISSUES: &str = "https://github.com/storytold/effectcraft/issues";

/// Related open-source apps (upstream siblings): (name, what it is, GitHub repo, app page).
pub const SIBLINGS: &[(&str, &str)] = &[
    ("PhotoCraft", "photocraft"),
    ("VectorCraft", "vectorcraft"),
    ("FilmCraft", "filmcraft"),
    ("LightCraft", "lightcraft"),
    ("PdfCraft", "pdfcraft"),
    ("DesignCraft", "designcraft"),
];

pub fn github_of(slug: &str) -> String {
    format!("https://github.com/storytold/{slug}")
}
pub fn page_of(slug: &str) -> String {
    format!("https://github.com/storytold/{slug}")
}
