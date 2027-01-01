//! Every visible text lives in assets/text. Code refers to it by key only.
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    fmt::Display,
    sync::{
        OnceLock,
        atomic::{AtomicU8, Ordering},
    },
};

const SOURCES: [&str; 2] = [
    include_str!("../assets/text/de.json"),
    include_str!("../assets/text/en.json"),
];
const NAMES: &str = include_str!("../assets/text/names.json");

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Lang {
    #[default]
    De,
    En,
}
static LANG: AtomicU8 = AtomicU8::new(0);
#[cfg(not(test))]
pub fn set(lang: Lang) {
    LANG.store(lang as u8, Ordering::Relaxed);
}
pub fn lang() -> Lang {
    #[cfg(test)]
    if let Some(lang) = TEST_LANG.get() {
        return lang;
    }
    if LANG.load(Ordering::Relaxed) == 0 {
        Lang::De
    } else {
        Lang::En
    }
}
// Tests run side by side, so each one switches only its own language.
#[cfg(test)]
thread_local!(static TEST_LANG: std::cell::Cell<Option<Lang>> = const { std::cell::Cell::new(None) });
#[cfg(test)]
pub fn set(lang: Lang) {
    TEST_LANG.set(Some(lang));
}
impl Lang {
    /// The first preferred macOS language. Everything except German gets English.
    pub fn system() -> Self {
        static SYSTEM: OnceLock<Lang> = OnceLock::new();
        *SYSTEM.get_or_init(|| {
            let list = std::process::Command::new("/usr/bin/defaults")
                .args(["read", "-g", "AppleLanguages"])
                .output()
                .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
                .unwrap_or_default();
            Self::first(&list)
        })
    }
    fn first(list: &str) -> Self {
        let tag: String = list
            .chars()
            .skip_while(|c| !c.is_ascii_alphabetic())
            .take_while(|c| c.is_ascii_alphabetic())
            .collect();
        if tag.eq_ignore_ascii_case("de") {
            Self::De
        } else {
            Self::En
        }
    }
}
type Table = HashMap<String, String>;
fn tables() -> &'static [Table; 2] {
    static TABLES: OnceLock<[Table; 2]> = OnceLock::new();
    TABLES.get_or_init(|| {
        SOURCES.map(|source| serde_json::from_str(source).expect("language files are valid JSON"))
    })
}
pub fn get(key: &str) -> &'static str {
    match tables()[lang() as usize].get(key) {
        Some(text) => text,
        None => panic!("missing text: {key}"),
    }
}
pub fn all<const N: usize>(keys: [&str; N]) -> [&'static str; N] {
    keys.map(get)
}
pub fn fill(key: &str, values: &[(&str, &dyn Display)]) -> String {
    let mut text = get(key).to_string();
    for (name, value) in values {
        text = text.replace(&["{", name, "}"].concat(), &value.to_string());
    }
    text
}
/// Look up a text and optionally insert named values.
macro_rules! tr {
    ($key:expr) => { $crate::text::get($key) };
    ($key:expr, $($name:ident = $value:expr),+ $(,)?) => {
        $crate::text::fill($key, &[$((stringify!($name), &$value as &dyn std::fmt::Display)),+])
    };
}

#[derive(Deserialize)]
pub struct Names {
    /// Short names of the German levels, lowest first.
    pub tiers: Vec<String>,
    pub leagues: Vec<String>,
    /// By country: Germany first, then the foreign leagues.
    pub first: Vec<Vec<String>>,
    pub last: Vec<Vec<String>>,
    pub germany: Vec<String>,
    pub abroad: Vec<String>,
}
pub fn names() -> &'static Names {
    static LIST: OnceLock<Names> = OnceLock::new();
    LIST.get_or_init(|| serde_json::from_str(NAMES).expect("the name file is valid JSON"))
}

/// Decimal numbers use a comma in German and a point in English.
pub fn dec(value: f32, digits: usize) -> String {
    local(format!("{value:.digits$}"))
}
pub fn signed(value: f32, digits: usize) -> String {
    local(format!("{value:+.digits$}"))
}
fn local(number: String) -> String {
    if lang() == Lang::De {
        number.replace('.', ",")
    } else {
        number
    }
}
pub fn percent(value: impl Display) -> String {
    fill("unit.percent", &[("n", &value)])
}
pub fn whole(value: i64) -> String {
    let digits = value.unsigned_abs().to_string();
    let mut text = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            text.push(if lang() == Lang::De { '.' } else { ',' });
        }
        text.push(digit);
    }
    if value < 0 {
        ["–", &text].concat()
    } else {
        text
    }
}
/// Large sums where space is short.
pub fn brief(value: i64) -> String {
    if value.abs() >= 1_000_000 {
        let text = tr!("unit.million", n = dec(value.abs() as f32 / 1e6, 1));
        if value < 0 {
            ["–", &text].concat()
        } else {
            text
        }
    } else {
        money(value)
    }
}
pub fn money(value: i64) -> String {
    if value < 0 {
        ["–", &fill("unit.money", &[("n", &whole(-value))])].concat()
    } else {
        fill("unit.money", &[("n", &whole(value))])
    }
}
pub fn season(year: usize) -> String {
    format!("{year}/{:02}", (year + 1) % 100)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn is_key(text: &str) -> bool {
        text.contains('.')
            && text.split('.').all(|part| {
                part.starts_with(|c: char| c.is_ascii_lowercase())
                    && part
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
            })
    }
    fn slots(text: &str) -> BTreeSet<String> {
        text.split('{')
            .skip(1)
            .filter_map(|part| part.split_once('}').map(|(name, _)| name.to_string()))
            .collect()
    }
    /// String literals of production code with their line numbers.
    fn literals(source: &str) -> Vec<(usize, String)> {
        let mut found = vec![];
        let chars: Vec<char> = source.chars().collect();
        let (mut i, mut line) = (0, 1);
        while i < chars.len() {
            match chars[i] {
                '\n' => line += 1,
                '/' if chars.get(i + 1) == Some(&'/') => {
                    while i + 1 < chars.len() && chars[i + 1] != '\n' {
                        i += 1;
                    }
                }
                '\'' if chars.get(i + 2) == Some(&'\'') => i += 2,
                '\'' if chars.get(i + 1) == Some(&'\\') && chars.get(i + 3) == Some(&'\'') => {
                    i += 3
                }
                '"' => {
                    let start = line;
                    let mut text = String::new();
                    i += 1;
                    while chars[i] != '"' {
                        if chars[i] == '\\' {
                            i += 1;
                        }
                        if chars[i] == '\n' {
                            line += 1;
                        }
                        text.push(chars[i]);
                        i += 1;
                    }
                    found.push((start, text));
                }
                _ => {}
            }
            i += 1;
        }
        found
    }
    fn sources() -> Vec<(String, String)> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut list = vec![];
        for dir in [root.clone(), root.join("ui")] {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                let name = path.file_name().unwrap().to_string_lossy().into_owned();
                if path.extension().is_some_and(|e| e == "rs")
                    && ![
                        "tests.rs",
                        "calibration.rs",
                        "longrun.rs",
                        "preview.rs",
                        "layout.rs",
                    ]
                    .contains(&name.as_str())
                {
                    let code = std::fs::read_to_string(&path).unwrap();
                    let code = code.split("#[cfg(test)]\nmod tests {").next().unwrap();
                    list.push((name, code.to_string()));
                }
            }
        }
        list
    }
    // Paths, protocols, switches and messages for developers. Nothing a player reads.
    const TECHNICAL: &[&str] = &[
        "../assets/text/de.json",
        "../assets/text/en.json",
        "../assets/text/names.json",
        "../assets/text/stories.json",
        "hall.json",
        "../Resources/assets",
        "assets",
        "Library/Application Support/Platzelf/career.json",
        "{name}-{}.json",
        "/usr/bin/defaults",
        "n",
        "name",
        "read",
        "-g",
        "AppleLanguages",
        "de",
        "bold",
        "arial-b",
        "/System/Library/Fonts/Supplemental/Arial Bold.ttf",
        // Names of rendered pictures and their parts.
        "summer",
        "autumn",
        "snow",
        "night",
        "stadium",
        "academy",
        "training",
        "medical",
        "scouting",
        "{}-site",
        "stadium/{stage}-{}.jpg",
        "grounds/{}.jpg",
        "grounds/parts.png",
        "grounds/parts-snow.png",
        "../../assets/grounds/parts.json",
    ];

    #[test]
    fn both_languages_are_complete() {
        let [de, en] = tables();
        let keys = |t: &Table| t.keys().cloned().collect::<BTreeSet<_>>();
        assert_eq!(keys(de), keys(en), "every key needs both languages");
        for (key, text) in de {
            assert!(is_key(key), "{key} is not a valid key");
            assert!(
                !text.trim().is_empty() && !en[key].trim().is_empty(),
                "{key} is empty"
            );
            assert_eq!(slots(text), slots(&en[key]), "{key} uses different values");
        }
    }
    #[test]
    fn code_contains_keys_but_no_visible_text() {
        let known = &tables()[0];
        let mut used = BTreeSet::new();
        let mut problems = vec![];
        for (file, code) in sources() {
            for (line, text) in literals(&code) {
                // Developer messages, serde attributes and environment names never reach the screen.
                let before = code.lines().nth(line - 1).unwrap_or_default().trim_start();
                let internal = ["#[", "println!", "std::env::", "use "]
                    .iter()
                    .any(|start| before.starts_with(start))
                    || [
                        "expect(",
                        "unreachable!(",
                        "panic!(",
                        "env!(",
                        "var_os(",
                        "args()",
                        "b\"",
                        "with_extension(",
                        "server.load(",
                        "#[path",
                    ]
                    .iter()
                    .any(|part| before.contains(part));
                if is_key(&text) && known.contains_key(&text) {
                    used.insert(text);
                    continue;
                }
                // Format strings may contain placeholders, symbols and numbers.
                let mut visible = String::new();
                let mut depth = 0;
                for c in text.chars() {
                    match c {
                        '{' => depth += 1,
                        '}' => depth -= 1,
                        _ if depth == 0 => visible.push(c),
                        _ => {}
                    }
                }
                let letters = visible.chars().filter(|c| c.is_alphabetic()).count();
                if letters > 0 && !internal && !TECHNICAL.contains(&text.as_str()) {
                    problems.push(format!("{file}:{line}: {text}"));
                }
            }
        }
        assert!(
            problems.is_empty(),
            "visible text or unknown keys:\n{}",
            problems.join("\n")
        );
        let unused: Vec<_> = known.keys().filter(|key| !used.contains(*key)).collect();
        assert!(unused.is_empty(), "unused texts: {unused:?}");
    }
    #[test]
    fn the_first_preferred_language_decides() {
        assert_eq!(Lang::first("(\n    \"de-DE\",\n    \"en-US\"\n)"), Lang::De);
        assert_eq!(Lang::first("(\n    \"en-GB\",\n    \"de-DE\"\n)"), Lang::En);
        assert_eq!(Lang::first("(\n    \"fr-FR\"\n)"), Lang::En);
        assert_eq!(Lang::first(""), Lang::En);
    }
}
