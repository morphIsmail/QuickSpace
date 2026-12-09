use std::{collections::HashMap, sync::LazyLock};

static MESSAGES: LazyLock<HashMap<String, HashMap<String, String>>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../src/locales.json")).expect("valid bundled translations")
});

pub fn supported(language: &str) -> bool {
    MESSAGES.contains_key(language)
}

pub fn text<'a>(language: &str, source: &'a str) -> &'a str {
    MESSAGES.get(language).and_then(|entries| entries.get(source)).map_or(source, String::as_str)
}

pub fn installed_language() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    let code = std::fs::read_to_string(exe.parent()?.join("quickspace-language.txt")).ok()?;
    supported(code.trim()).then(|| code.trim().to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_languages_cover_the_same_messages() {
        let expected = ["en", "cmn", "hi", "es", "ar", "fr", "bn", "pt", "id", "ur", "ru", "de", "ja", "pcm", "arz"];
        assert_eq!(MESSAGES.len(), expected.len());
        assert_eq!(crate::models::Config::default().settings.language, "en");
        assert_eq!(text("en", "Settings"), "Settings");
        for code in expected {
            assert!(supported(code));
            if code == "en" { continue; }
            let entries = &MESSAGES[code];
            assert_eq!(entries.len(), MESSAGES["ru"].len(), "{code}");
            for key in MESSAGES["ru"].keys() {
                assert!(entries.get(key).is_some_and(|v| !v.trim().is_empty()), "{code}: {key}");
            }
        }
        assert!(!supported("unknown"));
    }
}
