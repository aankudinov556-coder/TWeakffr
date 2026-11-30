//! Tiny localization layer. Strings live in `locales/<lang>.toml` (flat
//! `key = "value"` tables, dotted sections allowed) and are embedded into the
//! binary.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Lang {
    #[default]
    Ru,
    En,
}

impl Lang {
    pub const ALL: [Lang; 2] = [Lang::Ru, Lang::En];

    pub fn code(self) -> &'static str {
        match self {
            Lang::Ru => "ru",
            Lang::En => "en",
        }
    }

    pub fn native_name(self) -> &'static str {
        match self {
            Lang::Ru => "Русский",
            Lang::En => "English",
        }
    }

    fn source(self) -> &'static str {
        match self {
            Lang::Ru => include_str!("../locales/ru.toml"),
            Lang::En => include_str!("../locales/en.toml"),
        }
    }
}

/// Flattens a TOML document into `a.b.c -> string`.
pub fn flatten(src: &str) -> Result<HashMap<String, String>, String> {
    let value: toml::Table = toml::from_str(src).map_err(|e| e.to_string())?;
    let mut out = HashMap::new();
    fn rec(prefix: &str, t: &toml::Table, out: &mut HashMap<String, String>) -> Result<(), String> {
        for (k, v) in t {
            let key = if prefix.is_empty() {
                k.clone()
            } else {
                format!("{prefix}.{k}")
            };
            match v {
                toml::Value::String(s) => {
                    out.insert(key, s.clone());
                }
                toml::Value::Table(t) => rec(&key, t, out)?,
                other => return Err(format!("{key}: expected string, got {}", other.type_str())),
            }
        }
        Ok(())
    }
    rec("", &value, &mut out)?;
    Ok(out)
}

static TABLES: LazyLock<[HashMap<String, String>; 2]> = LazyLock::new(|| {
    [
        flatten(Lang::Ru.source()).expect("ru.toml is valid"),
        flatten(Lang::En.source()).expect("en.toml is valid"),
    ]
});

pub fn table(lang: Lang) -> &'static HashMap<String, String> {
    &TABLES[lang as usize]
}

/// Looks up `key` in `lang`, falling back to English and then to the key.
pub fn tr(lang: Lang, key: &str) -> &str {
    table(lang)
        .get(key)
        .or_else(|| table(Lang::En).get(key))
        .map(String::as_str)
        .unwrap_or(key)
}

/// Like [`tr`] with `{name}` placeholders replaced.
pub fn tr_args(lang: Lang, key: &str, args: &[(&str, &str)]) -> String {
    let mut s = tr(lang, key).to_owned();
    for (name, value) in args {
        s = s.replace(&format!("{{{name}}}"), value);
    }
    s
}

pub fn has_key(lang: Lang, key: &str) -> bool {
    table(lang).contains_key(key)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::catalog;
    use crate::cleaner::TARGETS;
    use crate::model::{Category, Risk};
    use crate::profiles::ProfileId;
    use std::collections::BTreeSet;

    #[test]
    fn locales_parse() {
        for l in Lang::ALL {
            assert!(!table(l).is_empty());
        }
    }

    #[test]
    fn locales_have_identical_keys() {
        let ru: BTreeSet<_> = table(Lang::Ru).keys().collect();
        let en: BTreeSet<_> = table(Lang::En).keys().collect();
        let only_ru: Vec<_> = ru.difference(&en).collect();
        let only_en: Vec<_> = en.difference(&ru).collect();
        assert!(only_ru.is_empty(), "keys only in ru: {only_ru:?}");
        assert!(only_en.is_empty(), "keys only in en: {only_en:?}");
    }

    #[test]
    fn placeholders_match_between_languages() {
        let re = |s: &str| -> BTreeSet<String> {
            let mut out = BTreeSet::new();
            let mut rest = s;
            while let Some(i) = rest.find('{') {
                if let Some(j) = rest[i..].find('}') {
                    out.insert(rest[i..i + j + 1].to_owned());
                    rest = &rest[i + j + 1..];
                } else {
                    break;
                }
            }
            out
        };
        for (k, v) in table(Lang::Ru) {
            let en = &table(Lang::En)[k];
            assert_eq!(re(v), re(en), "placeholder mismatch in {k}");
        }
    }

    #[test]
    fn no_empty_strings() {
        for l in Lang::ALL {
            for (k, v) in table(l) {
                assert!(!v.trim().is_empty(), "{} has empty {k}", l.code());
            }
        }
    }

    #[test]
    fn every_catalog_entity_is_translated() {
        let mut missing = Vec::new();
        let mut keys: Vec<String> = Vec::new();
        for t in &catalog().tweaks {
            keys.push(t.name_key());
            keys.push(t.desc_key());
        }
        for c in Category::ALL {
            keys.push(format!("cat.{}.name", c.key()));
            keys.push(format!("cat.{}.desc", c.key()));
        }
        for p in ProfileId::ALL {
            keys.push(format!("profile.{}.name", p.key()));
            keys.push(format!("profile.{}.desc", p.key()));
        }
        for t in TARGETS {
            keys.push(format!("clean.{}.name", t.id));
            keys.push(format!("clean.{}.desc", t.id));
        }
        for r in [Risk::Safe, Risk::Moderate, Risk::Dangerous] {
            keys.push(format!("risk.{}", r.key()));
        }
        for l in Lang::ALL {
            for k in &keys {
                if !has_key(l, k) {
                    missing.push(format!("{}: {k}", l.code()));
                }
            }
        }
        assert!(missing.is_empty(), "missing translations:\n{}", missing.join("\n"));
    }

    #[test]
    fn no_orphan_tweak_translations() {
        for l in Lang::ALL {
            for k in table(l).keys() {
                if let Some(rest) = k.strip_prefix("tweak.") {
                    let id = rest.rsplit_once('.').unwrap().0;
                    assert!(catalog().get(id).is_some(), "orphan translation {k}");
                }
            }
        }
    }

    #[test]
    fn fallback_and_args() {
        assert_eq!(tr(Lang::Ru, "definitely.missing"), "definitely.missing");
        let s = tr_args(Lang::En, "test.greeting", &[("name", "Byte")]);
        assert_eq!(s, "Hello, Byte!");
    }
}
