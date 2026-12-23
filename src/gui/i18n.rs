use serde_json::Value;
use std::collections::HashMap;

pub struct I18n {
    language: String,
    tables: HashMap<String, HashMap<String, String>>,
}

impl I18n {
    pub fn new(language: &str) -> Self {
        let mut tables = HashMap::new();
        tables.insert(
            "ru".to_string(),
            parse_locale(include_str!("../../resources/gui_locales/ru_ru.json")),
        );
        tables.insert(
            "en".to_string(),
            parse_locale(include_str!("../../resources/gui_locales/en_us.json")),
        );
        tables.insert(
            "en-US".to_string(),
            parse_locale(include_str!("../../resources/gui_locales/en_us.json")),
        );
        tables.insert(
            "en-GB".to_string(),
            parse_locale(include_str!("../../resources/gui_locales/en_gb.json")),
        );

        let mut instance = Self {
            language: "ru".to_string(),
            tables,
        };
        instance.set_language(language);
        instance
    }

    pub fn set_language(&mut self, language: &str) {
        self.language = if self.tables.contains_key(language) {
            language.to_string()
        } else if language.starts_with("en") {
            "en".to_string()
        } else {
            "ru".to_string()
        };
    }

    pub fn is_russian(&self) -> bool {
        self.language == "ru"
    }

    pub fn tr<'a>(&'a self, key: &'a str) -> &'a str {
        if let Some(table) = self.tables.get(&self.language)
            && let Some(value) = table.get(key)
        {
            return value.as_str();
        }
        if let Some(fallback) = self.tables.get("ru")
            && let Some(value) = fallback.get(key)
        {
            return value.as_str();
        }
        key
    }
}

fn parse_locale(raw: &str) -> HashMap<String, String> {
    let parsed: Value = serde_json::from_str(raw).unwrap_or(Value::Null);
    let mut map = HashMap::new();
    if let Some(object) = parsed.as_object() {
        for (key, value) in object {
            if let Some(text) = value.as_str() {
                map.insert(key.clone(), text.to_string());
            }
        }
    }
    map
}
