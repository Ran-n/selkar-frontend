/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 17:08:54.392549
+ Revised: 	2026/12/24 17:23:37.747590
*/

//! The language and the look chosen for this device, and the page's colours for that look.

use dioxus::prelude::*;
use selkar_device::{Choices, Theme};
use selkar_i18n::Lang;
use selkar_locale::device_language;

/// The dark value of every colour role; the light ones are in `theme.css`.
const DARK: &str = include_str!("../assets/dark.css");

/// The choices of this device. Copying it copies the handles.
#[derive(Clone, Copy)]
pub struct Device {
    choices: Signal<Choices>,
    lang: Signal<Lang>,
}

/// Provides the choices to every screen: call it once, at the app's root.
pub fn use_device_choices(given: Choices) -> Device {
    use_context_provider(|| Device {
        choices: Signal::new(given),
        lang: Signal::new(given.lang.unwrap_or_else(device_language)),
    })
}

/// The choices the shell provides.
#[must_use]
pub fn use_device() -> Device {
    use_context()
}

impl Device {
    /// The language of every text.
    #[must_use]
    pub fn lang(&self) -> Lang {
        (self.lang)()
    }

    /// What is chosen.
    #[must_use]
    pub fn choices(&self) -> Choices {
        (self.choices)()
    }

    /// Changes the choices, now and for the next start.
    pub fn choose(mut self, change: impl FnOnce(&mut Choices)) {
        let mut choices = *self.choices.peek();
        change(&mut choices);
        choices.save();
        self.choices.set(choices);
        self.lang.set(choices.lang.unwrap_or_else(device_language));
    }
}

/// The rules that give the page the colours of `theme`. They go after the style sheet.
#[must_use]
pub fn colours_of(theme: Theme) -> String {
    match theme {
        Theme::System => format!("@media (prefers-color-scheme: dark) {{ {DARK} }}"),
        Theme::Light => ":root { color-scheme: light; }".into(),
        Theme::Dark => format!("{DARK} :root {{ color-scheme: dark; }}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_every_role_has_a_dark_value() {
        let roles = |css: &str| -> Vec<String> {
            let lines = css.lines().map(str::trim).filter(|line| line.starts_with("--"));
            lines
                .filter_map(|line| line.split_once(':'))
                .map(|(role, _)| role.to_owned())
                .collect()
        };
        let light = crate::THEME.split_once('}').map(|(root, _)| roles(root));
        assert_eq!(light, Some(roles(DARK)));
        assert!(!roles(DARK).is_empty());
    }

    #[test]
    fn unit_only_the_light_look_has_no_dark_values() {
        assert!(!colours_of(Theme::Light).contains("--ground"));
        assert!(colours_of(Theme::System).starts_with("@media (prefers-color-scheme: dark)"));
        assert!(colours_of(Theme::Dark).contains("--ground") && !colours_of(Theme::Dark).contains("@media"));
    }
}
