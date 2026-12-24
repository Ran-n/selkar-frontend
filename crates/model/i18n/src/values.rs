/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:36.278847
+ Revised: 	2026/12/24 15:15:36.278847
*/

//! Numbers, days and prices inside texts, written the way each language does.

use jiff::civil::{Date, DateTime};

use crate::Lang;

/// `template` with each `{0}`, `{1}`… replaced by its value.
#[must_use]
pub fn fill(template: &str, values: &[&str]) -> String {
    let numbered = values.iter().enumerate();
    numbered.fold(template.to_owned(), |text, (number, value)| {
        text.replace(&format!("{{{number}}}"), value)
    })
}

const ENGLISH_MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const GALICIAN_MONTHS: [&str; 12] = [
    "xaneiro", "febreiro", "marzo", "abril", "maio", "xuño", "xullo", "agosto", "setembro", "outubro", "novembro",
    "decembro",
];

impl Lang {
    /// A day, such as `10 January 2027`.
    #[must_use]
    pub fn day(self, day: Date) -> String {
        let month = usize::try_from(day.month() - 1).unwrap_or_default();
        match self {
            Self::English => format!("{} {} {}", day.day(), ENGLISH_MONTHS[month], day.year()),
            Self::Galician => format!("{} de {} de {}", day.day(), GALICIAN_MONTHS[month], day.year()),
        }
    }

    /// A day and its time.
    #[must_use]
    pub fn moment(self, moment: DateTime) -> String {
        let time = moment.strftime("%H:%M");
        match self {
            Self::English => format!("{} at {time}", self.day(moment.date())),
            Self::Galician => format!("{} ás {time}", self.day(moment.date())),
        }
    }

    /// A price in a currency with two decimals.
    #[must_use]
    pub fn price(self, cents: i64, currency: &str) -> String {
        let (whole, part) = (cents / 100, cents % 100);
        match (self, currency) {
            (Self::English, "EUR") => format!("€{whole}.{part:02}"),
            (Self::English, "GBP") => format!("£{whole}.{part:02}"),
            (Self::English, "USD") => format!("${whole}.{part:02}"),
            (Self::English, code) => format!("{code} {whole}.{part:02}"),
            (Self::Galician, "EUR") => format!("{whole},{part:02} €"),
            (Self::Galician, code) => format!("{whole},{part:02} {code}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use jiff::civil::{date, datetime};

    use super::*;

    #[test]
    fn unit_values_are_written_as_each_language_does() {
        let (english, galician) = (Lang::English, Lang::Galician);
        assert_eq!(english.day(date(2027, 1, 10)), "10 January 2027");
        assert_eq!(galician.day(date(2027, 12, 1)), "1 de decembro de 2027");
        let evening = datetime(2027, 6, 3, 21, 5, 0, 0);
        assert_eq!(english.moment(evening), "3 June 2027 at 21:05");
        assert_eq!(galician.moment(evening), "3 de xuño de 2027 ás 21:05");
        assert_eq!(
            (english.price(1205, "EUR"), galician.price(1205, "EUR")),
            ("€12.05".into(), "12,05 €".into())
        );
        assert_eq!(
            (english.price(5, "SEK"), galician.price(5, "SEK")),
            ("SEK 0.05".into(), "0,05 SEK".into())
        );
        assert_eq!(
            (english.price(100, "GBP"), english.price(100, "USD")),
            ("£1.00".into(), "$1.00".into())
        );
    }

    #[test]
    fn unit_both_languages_leave_the_same_gaps() {
        let gaps = |lang: Lang| -> Vec<(usize, usize)> {
            let texts = format!("{:?}", lang.strings());
            texts
                .split(", ")
                .map(|text| (text.matches("{0}").count(), text.matches("{1}").count()))
                .collect()
        };
        let count = |lang| {
            gaps(lang)
                .iter()
                .fold((0, 0), |sum, gap| (sum.0 + gap.0, sum.1 + gap.1))
        };
        assert_eq!(count(Lang::English), count(Lang::Galician));
        assert_eq!(fill("{0} of {1}", &["2", "4"]), "2 of 4");
    }
}
