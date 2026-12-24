/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:22:10.195537
+ Revised: 	2026/12/24 15:15:33.654698
*/

//! The language the device asks for, and its time zone.

use jiff::tz::TimeZone;
use selkar_i18n::Lang;

/// The first of the device's languages that the app has, else English.
#[must_use]
pub fn device_language() -> Lang {
    first_known(sys_locale::get_locales())
}

/// The device's time zone, else UTC.
#[must_use]
pub fn device_zone() -> TimeZone {
    TimeZone::try_system().unwrap_or_else(|error| {
        tracing::warn!(target: "selkar::locale", %error, "the device has no time zone; using UTC");
        TimeZone::UTC
    })
}

fn first_known(tags: impl Iterator<Item = String>) -> Lang {
    tags.filter_map(|tag| Lang::from_tag(&tag)).next().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_the_first_known_language_wins() {
        let tags = |list: &[&str]| first_known(list.iter().map(ToString::to_string).collect::<Vec<_>>().into_iter());
        assert_eq!(tags(&["pt-PT", "gl-ES", "en-GB"]), Lang::Galician);
        assert_eq!(tags(&["pt-PT"]), Lang::English);
        assert_eq!(tags(&[]), Lang::English);
    }
}
