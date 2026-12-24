/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 17:08:50.165517
+ Revised: 	2026/12/24 18:12:31.421332
*/

//! What is chosen for this device, whoever is signed in: the language and the look. It is read before the first frame,
//! so nothing changes under the person's eyes: from a file beside the app's data, or from the browser's storage. What an
//! account chooses is kept elsewhere (`crates/ui/shared/src/memory.rs`).

use selkar_i18n::Lang;
use serde::{Deserialize, Serialize};

#[cfg(not(target_arch = "wasm32"))]
#[path = "file.rs"]
mod place;
#[cfg(target_arch = "wasm32")]
#[path = "browser.rs"]
mod place;

const LOG: &str = "selkar::device";

/// The look.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    /// As the system's.
    #[default]
    System,
    /// Always light.
    Light,
    /// Always dark.
    Dark,
}

impl Theme {
    /// Every look.
    pub const ALL: [Self; 3] = [Self::System, Self::Light, Self::Dark];
}

/// The choices of this device.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Choices {
    /// The language, or the system's.
    pub lang: Option<Lang>,
    /// The look.
    pub theme: Theme,
}

/// The choices as they are written down.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Written {
    lang: Option<String>,
    theme: Theme,
}

impl Choices {
    /// The choices kept on this device; without any, or when they can't be read, everything follows the system.
    #[must_use]
    pub fn read() -> Self {
        place::read().map_or_else(Self::default, |text| Self::parse(&text))
    }

    /// Keeps them for the next start. A failure is only logged: the choice still holds until the app closes.
    pub fn save(self) {
        if let Err(error) = place::write(&self.text()) {
            tracing::warn!(target: LOG, %error, "the choices of this device could not be kept");
        }
    }

    fn parse(text: &str) -> Self {
        let written: Written = serde_json::from_str(text).unwrap_or_else(|error| {
            tracing::warn!(target: LOG, %error, "the choices of this device could not be read");
            Written::default()
        });
        Self {
            lang: written.lang.as_deref().and_then(Lang::from_tag),
            theme: written.theme,
        }
    }

    fn text(self) -> String {
        let written = Written {
            lang: self.lang.map(|lang| lang.code().to_owned()),
            theme: self.theme,
        };
        serde_json::json!(written).to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_what_is_written_is_read_back() {
        for lang in [None, Some(Lang::Galician), Some(Lang::English)] {
            for theme in Theme::ALL {
                let choices = Choices { lang, theme };
                assert_eq!(Choices::parse(&choices.text()), choices);
            }
        }
    }

    /// In the folder `.cargo/config.toml` gives the tests.
    #[test]
    fn unit_what_is_kept_holds_at_the_next_start() {
        let choices = Choices {
            lang: Some(Lang::Galician),
            theme: Theme::Dark,
        };
        choices.save();
        assert_eq!(Choices::read(), choices);
        Choices::default().save();
        assert_eq!(Choices::read(), Choices::default());
    }

    #[test]
    fn unit_what_cannot_be_read_follows_the_system() {
        for text in ["", "{", "{\"theme\":\"sepia\"}", "{\"lang\":\"fr\"}", "{}"] {
            assert_eq!(Choices::parse(text), Choices::default(), "{text}");
        }
    }
}
