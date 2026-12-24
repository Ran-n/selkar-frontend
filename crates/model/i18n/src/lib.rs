/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:22:06.875337
+ Revised: 	2026/12/24 12:22:06.875337
*/

//! Every text the app shows, in every language. A language is one [`Strings`], so a missing text
//! doesn't compile.

mod locales;

/// A language the app speaks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lang {
    /// English, also used when the device asks for a language the app doesn't have.
    #[default]
    English,
    /// Galician.
    Galician,
}

impl Lang {
    /// Every language.
    pub const ALL: [Self; 2] = [Self::Galician, Self::English];

    /// The language for a tag such as `gl-ES`, if the app has it.
    #[must_use]
    pub fn from_tag(tag: &str) -> Option<Self> {
        let primary = tag.split(['-', '_']).next()?.to_ascii_lowercase();
        Self::ALL.into_iter().find(|lang| lang.code() == primary)
    }

    /// Its ISO 639-1 code.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Galician => "gl",
        }
    }

    /// Its texts.
    #[must_use]
    pub fn strings(self) -> &'static Strings {
        match self {
            Self::English => &locales::ENGLISH,
            Self::Galician => &locales::GALICIAN,
        }
    }
}

/// One language's texts.
#[derive(Debug, PartialEq, Eq)]
pub struct Strings {
    /// What the app is for, under its name.
    pub tagline: &'static str,
    /// While the server hasn't answered.
    pub checking: &'static str,
    /// The server works.
    pub connected: &'static str,
    /// The server doesn't answer.
    pub unreachable: &'static str,
    /// What to do when it doesn't.
    pub unreachable_hint: &'static str,
    /// The button that asks again.
    pub retry: &'static str,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_tags_find_their_language() {
        assert_eq!(Lang::from_tag("gl-ES"), Some(Lang::Galician));
        assert_eq!(Lang::from_tag("EN_us"), Some(Lang::English));
        assert_eq!(Lang::from_tag("fr"), None);
        assert_eq!(Lang::from_tag(""), None);
    }

    #[test]
    fn unit_languages_have_their_own_texts() {
        assert_ne!(Lang::English.strings(), Lang::Galician.strings());
    }
}
