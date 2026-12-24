/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:22:06.875337
+ Revised: 	2026/12/24 17:23:26.016796
*/

//! Every text the app shows, in every language. A language is one [`Strings`], so a missing text
//! doesn't compile.

mod locales;
mod notice_strings;
mod preorder_strings;
mod settings_strings;
mod strings;
mod update_strings;
mod values;

pub use notice_strings::{KindStrings, NoticeStrings};
pub use preorder_strings::{PreorderStrings, SellingStrings};
pub use settings_strings::SettingsStrings;
pub use strings::Strings;
pub use update_strings::UpdateStrings;
pub use values::fill;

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

    /// Its name, in itself.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Galician => "Galego",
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

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use selkar_accounts::{Failure, Refusal};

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

    #[test]
    fn unit_every_failure_has_its_own_text() {
        use Refusal::*;
        let refusals = [
            WrongCredentials,
            TooManyAttempts,
            EmailTaken,
            InvalidEmail,
            InvalidDisplayName,
            InvalidPassword,
            NameTaken,
            InvalidName,
            InvalidDescription,
            InvalidNote,
            InvalidTitle,
            InvalidPrice,
            InvalidQuantity,
            InvalidDate,
            DeadlinePassed,
            NotEditable,
            SignUpsClosed,
            OverStock,
            Undecided,
            VendorNotApproved,
            Changed,
            Other,
        ];
        let failures = refusals.map(Failure::Refused).into_iter();
        let failures: Vec<_> = failures.chain([Failure::SignedOut, Failure::Unreachable]).collect();
        for lang in Lang::ALL {
            let texts: HashSet<_> = failures
                .iter()
                .map(|failure| lang.strings().failure(*failure))
                .collect();
            assert_eq!(texts.len(), failures.len(), "{lang:?} says two of them the same way");
            assert!(!texts.contains(""));
        }
    }
}
