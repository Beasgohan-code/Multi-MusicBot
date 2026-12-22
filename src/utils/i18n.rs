//! Multi-language localization & localized command alias loader (`strings/`).

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use anyhow::Result;

// Validate argument identities before displaying a translated message. Reordering is allowed.
fn usable_translation(text:&str,english:Option<&String>)->bool {
    static FIELDS:once_cell::sync::Lazy<regex::Regex>=once_cell::sync::Lazy::new(||regex::Regex::new(r"\{[0-9]+\}").expect("fixed placeholder pattern"));
    if text.trim().is_empty(){return false;}
    let Some(english)=english else{return true;};
    let fields=|value:&str|FIELDS.find_iter(value).map(|m|m.as_str().to_string()).collect::<std::collections::BTreeSet<_>>();
    fields(text)==fields(english)
}

#[derive(Debug, Clone, Default)]
pub struct I18n {
    pub langs: HashMap<String, HashMap<String, String>>,
    pub cmds: HashMap<String, HashMap<String, Vec<String>>>,
    pub helpers: HashMap<String, HashMap<String, String>>,
    /// Flattened reverse map: lowercase command alias -> canonical command key (e.g. "play" -> "PLAY_COMMAND")
    pub alias_to_key: HashMap<String, String>,
    /// Localized alias -> canonical English command (e.g. Hindi vplay alias -> "vplay"),
    /// so flags like video/force/channel survive localization.
    pub alias_to_canonical: HashMap<String, String>,
}

impl I18n {
    pub fn load<P: AsRef<Path>>(strings_dir: P) -> Result<Self> {
        let base = strings_dir.as_ref();
        let mut i18n = Self::default();

        // Load strings/langs/*.yml
        let langs_dir = base.join("langs");
        if langs_dir.is_dir() {
            for entry in fs::read_dir(&langs_dir)? {
                let path = entry?.path();
                if path.extension().and_then(|e| e.to_str()) == Some("yml") {
                    if let Some(code) = path.file_stem().and_then(|s| s.to_str()) {
                        let raw = fs::read_to_string(&path)?;
                        if let Ok(map) = serde_yml::from_str::<HashMap<String, serde_yml::Value>>(&raw) {
                            let converted = map
                                .into_iter()
                                .filter_map(|(k, v)| match v {
                                    serde_yml::Value::String(s) => Some((k, s)),
                                    _ => None,
                                })
                                .collect();
                            i18n.langs.insert(code.to_string(), converted);
                        }
                    }
                }
            }
        }

        // Load strings/cmds/*.yml — English first (deterministic), so
        // alias collisions resolve the same way on every restart.
        let cmds_dir = base.join("cmds");
        if cmds_dir.is_dir() {
            let mut paths: Vec<_> = fs::read_dir(&cmds_dir)?
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("yml"))
                .collect();
            paths.sort_by_key(|p| {
                let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("");
                (stem != "en", stem.to_string())
            });
            // English alias lists, for canonical mapping by index.
            let mut en_map: HashMap<String, Vec<String>> = HashMap::new();
            for path in &paths {
                if let Some(code) = path.file_stem().and_then(|s| s.to_str()) {
                    let raw = fs::read_to_string(path)?;
                    if let Ok(map) = serde_yml::from_str::<HashMap<String, Vec<String>>>(&raw) {
                        if code == "en" {
                            en_map = map.clone();
                        }
                        for (cmd_key, aliases) in &map {
                            for (idx, alias) in aliases.iter().enumerate() {
                                let key = alias.to_ascii_lowercase();
                                i18n.alias_to_key
                                    .entry(key.clone())
                                    .or_insert_with(|| cmd_key.clone());
                                if let Some(en_aliases) = en_map.get(cmd_key) {
                                    let canonical = en_aliases
                                        .get(idx)
                                        .or_else(|| en_aliases.first())
                                        .cloned();
                                    if let Some(canonical) = canonical {
                                        i18n.alias_to_canonical
                                            .entry(key)
                                            .or_insert(canonical);
                                    }
                                }
                            }
                        }
                        i18n.cmds.insert(code.to_string(), map);
                    }
                }
            }
        }

        // Load strings/helpers/*.yml
        let helpers_dir = base.join("helpers");
        if helpers_dir.is_dir() {
            for entry in fs::read_dir(&helpers_dir)? {
                let path = entry?.path();
                if path.extension().and_then(|e| e.to_str()) == Some("yml") {
                    if let Some(code) = path.file_stem().and_then(|s| s.to_str()) {
                        let raw = fs::read_to_string(&path)?;
                        if let Ok(map) = serde_yml::from_str::<HashMap<String, serde_yml::Value>>(&raw) {
                            let converted = map
                                .into_iter()
                                .filter_map(|(k, v)| match v {
                                    serde_yml::Value::String(s) => Some((k, s)),
                                    _ => None,
                                })
                                .collect();
                            i18n.helpers.insert(code.to_string(), converted);
                        }
                    }
                }
            }
        }

        Ok(i18n)
    }

    pub fn get(&self, lang: &str, key: &str) -> String {
        let english=self.langs.get("en").and_then(|map|map.get(key));
        let text = self.langs
            .get(lang)
            .and_then(|map|map.get(key))
            .filter(|text|usable_translation(text, english))
            .or_else(||english.filter(|text|!text.trim().is_empty()))
            .map(String::as_str)
            .unwrap_or(key);
        crate::utils::premium_emoji::normalize_emoji_html(text)
    }

    pub fn canonical_command(&self, cmd: &str) -> Option<&str> {
        self.alias_to_canonical
            .get(&cmd.to_ascii_lowercase())
            .map(String::as_str)
    }

    pub fn resolve_command_key(&self, cmd: &str) -> Option<&str> {
        self.alias_to_key
            .get(&cmd.to_ascii_lowercase())
            .map(String::as_str)
    }

    pub fn available_languages(&self) -> Vec<String> {
        let mut langs: Vec<String> = self.langs.keys().cloned().collect();
        langs.sort();
        langs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blank_and_mismatched_placeholders_use_english() {
        let mut i18n=I18n::default();
        i18n.langs.insert("en".into(),HashMap::from([("message".into(),"Hello {0} / {1}".into())]));
        for bad in [" ","Hello {0}","Hello {0} / {2}"] {
            i18n.langs.insert("test".into(),HashMap::from([("message".into(),bad.into())]));
            assert_eq!(i18n.get("test","message"),"Hello {0} / {1}");
        }
        i18n.langs.insert("test".into(),HashMap::from([("message".into(),"{1} — {0}".into())]));
        assert_eq!(i18n.get("test","message"),"{1} — {0}");
        assert_eq!(i18n.get("unknown","message"),"Hello {0} / {1}");
        assert_eq!(i18n.get("test","missing"),"missing");
        assert!(usable_translation("custom locale-only message",None));
    }

    #[test]
    fn corrected_play_help_is_loaded_in_expanded_locales() {
        let i18n = I18n::load("strings").unwrap();
        for code in "bn de es fr id it ml ms pa pl pt ru sw ta te uk vi".split_whitespace() {
            let play = i18n.get(code, "help_play_body");
            let playlist = i18n.get(code, "help_plist_body");
            assert_ne!(play, i18n.get("en", "help_play_body"), "{code}");
            assert_ne!(playlist, i18n.get("en", "help_plist_body"), "{code}");
            for placeholder in ["{0}", "{1}", "{2}", "{3}"] {
                assert_eq!(play.matches(placeholder).count(), 1, "{code}");
            }
            for command in ["/playforce", "/vplay", "/cplay", "/autoplay", "/instantplay", "/radio"] {
                assert!(play.contains(command), "{code}:{command}");
            }
            for command in ["/playplaylist", "/vplayplaylist"] {
                assert!(playlist.contains(command), "{code}:{command}");
            }
        }
    }

    #[test]
    fn expanded_helper_catalogues_load_without_english_fallback() {
        let i18n = I18n::load("strings").unwrap();
        for code in "bn de es fr id it ml ms pa pl pt ru sw ta te uk vi".split_whitespace() {
            let raw = std::fs::read_to_string(format!("strings/helpers/{code}.yml")).unwrap();
            let parsed: HashMap<String, String> = serde_yml::from_str(&raw).unwrap();
            assert_eq!(parsed.len(), 9, "{code}");
            for (key, text) in parsed {
                assert_eq!(i18n.helpers[code][&key], text);
                assert_ne!(text, i18n.helpers["en"][&key], "{code}:{key}");
            }
        }
    }

    #[test]
    fn forty_starter_locales_load_and_fall_back_to_english() {
        let i18n = I18n::load("strings").unwrap();
        let codes = "bn gu kn ml mr or pa ta te ur ne si fa ps he id ms th vi zh ja ko es fr de it pt ru uk pl nl sv no da fi el ro hu cs sw";
        assert_eq!(i18n.available_languages().len(), 50);
        for code in codes.split_whitespace() {
            let raw = std::fs::read_to_string(format!("strings/langs/{code}.yml")).unwrap();
            let parsed: HashMap<String, String> = serde_yml::from_str(&raw).unwrap();
            assert!(parsed.len() >= 14, "{code}");
            assert!(i18n.get(code, "start_1").contains("{0}"), "{code}");
            assert_ne!(i18n.get(code, "lang_2"), i18n.get("en", "lang_2"), "{code}");
            let missing = i18n.langs["en"].keys().find(|key| !parsed.contains_key(*key))
                .expect("starter/expanded packs still have untranslated fields");
            assert_eq!(i18n.get(code, missing), i18n.get("en", missing), "{code}:{missing}");
            if let Some(translated) = parsed.get("general_1") {
                assert_eq!(i18n.get(code, "general_1"), crate::utils::premium_emoji::normalize_emoji_html(translated));
            }
        }
    }

    #[test]
    fn localized_start_preserves_content_and_obeys_emoji_mode() {
        let i18n = I18n::load("strings").unwrap();
        for lang in ["en", "hi", "tr", "ar", "as", "ckb", "my"] {
            let raw = &i18n.langs[lang]["start_1"];
            let rendered = i18n.get(lang, "start_1");
            assert_eq!(rendered, crate::utils::premium_emoji::normalize_emoji_html(raw));
            assert!(rendered.contains("{0}"));
            if !crate::utils::premium_emoji::premium_enabled() {
                assert!(!rendered.contains("<tg-emoji"));
            }
        }
        assert_eq!(i18n.get("missing", "missing_key"), "missing_key");
    }

    #[test]
    fn loads_repo_strings_and_command_aliases() {
        let i18n = I18n::load("strings").expect("load strings/");
        assert!(i18n.langs.contains_key("en"));
        assert!(i18n.langs.contains_key("hi"));
        assert_eq!(i18n.resolve_command_key("play"), Some("PLAY_COMMAND"));
        assert_eq!(i18n.resolve_command_key("vplay"), Some("PLAY_COMMAND"));
        assert_eq!(i18n.resolve_command_key("gcast"), Some("BROADCAST_COMMAND"));
    }
}
