/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:36.420057
+ Revised: 	2026/12/24 15:15:36.420057
*/

//! What a vendor writes in a preorder's form, and the terms it becomes.

use jiff::civil::{Date, DateTime};
use jiff::tz::TimeZone;
use jiff::{Timestamp, ToSpan};
use selkar_accounts::Refusal;
use serde::Serialize;

use crate::{Preorder, PreorderStatus};

/// The currencies the form offers; each has two decimals.
pub const CURRENCIES: [&str; 9] = ["EUR", "USD", "GBP", "CHF", "PLN", "SEK", "NOK", "DKK", "CZK"];

const MINUTES: &str = "%Y-%m-%dT%H:%M";

/// One thing that can be written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Term {
    /// The title and the description.
    Texts,
    /// The price and its currency.
    Price,
    /// How many there are.
    Total,
    /// The most per buyer.
    MaxPerBuyer,
    /// When sign-ups end.
    Deadline,
    /// When the units should arrive.
    Expected,
}

impl Term {
    /// Whether it can still change in that status (the table in the backend's `docs/api.md`).
    #[must_use]
    pub fn is_editable(self, status: PreorderStatus) -> bool {
        match status {
            PreorderStatus::Draft => true,
            PreorderStatus::Open => !matches!(self, Self::Price | Self::Deadline),
            PreorderStatus::Closed | PreorderStatus::Ordered => matches!(self, Self::Total | Self::Expected),
            PreorderStatus::Arrived => self == Self::Total,
            PreorderStatus::Fulfilled | PreorderStatus::Cancelled => false,
        }
    }
}

/// The form, as it is written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Form {
    /// What it is.
    pub title: String,
    /// More about it.
    pub description: String,
    /// One unit's price, such as `12,50`; empty for none.
    pub price: String,
    /// One of [`CURRENCIES`].
    pub currency: String,
    /// The units there are; empty for as many as are asked for.
    pub total: String,
    /// The most per buyer.
    pub max_per_buyer: String,
    /// The local day and time sign-ups end, as the browser's field writes it: `2027-01-10T21:00`.
    pub closes_at: String,
    /// The day the units should arrive, `2027-02-01`; empty for unknown.
    pub expected_on: String,
}

/// The terms to send. Only those that can still change are there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Terms {
    #[serde(skip_serializing_if = "Option::is_none")]
    title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    unit_price_cents: Option<Option<i64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    currency: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    total_quantity: Option<Option<i32>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_per_buyer: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    closes_at: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    expected_on: Option<Option<Date>>,
}

impl Form {
    /// An empty form that closes in two weeks at this hour.
    #[must_use]
    pub fn new(now: Timestamp, zone: &TimeZone) -> Self {
        let deadline = now.to_zoned(zone.clone()).datetime().saturating_add(14.days());
        Self {
            title: String::new(),
            description: String::new(),
            price: String::new(),
            currency: CURRENCIES[0].into(),
            total: String::new(),
            max_per_buyer: "1".into(),
            closes_at: deadline.strftime(MINUTES).to_string(),
            expected_on: String::new(),
        }
    }

    /// The preorder's terms, to change them.
    #[must_use]
    pub fn of(preorder: &Preorder, zone: &TimeZone) -> Self {
        let deadline = preorder.closes_at.to_zoned(zone.clone());
        let written = |number: Option<i32>| number.map(|number| number.to_string()).unwrap_or_default();
        Self {
            title: preorder.title.clone(),
            description: preorder.description.clone(),
            price: preorder.unit_price_cents.map(price_text).unwrap_or_default(),
            currency: preorder.currency.clone().unwrap_or_else(|| CURRENCIES[0].into()),
            total: written(preorder.total_quantity),
            max_per_buyer: preorder.max_per_buyer.to_string(),
            closes_at: deadline.strftime(MINUTES).to_string(),
            expected_on: preorder.expected_on.map(|day| day.to_string()).unwrap_or_default(),
        }
    }

    /// The terms that can change in `status`, or what is written wrong.
    pub fn terms(&self, status: PreorderStatus, zone: &TimeZone) -> Result<Terms, Refusal> {
        let can = |term: Term| term.is_editable(status);
        let price = price(&self.price)?;
        let currency = price.map(|_| self.currency.clone());
        let total = optional(&self.total, |text| text.parse().ok()).ok_or(Refusal::InvalidQuantity)?;
        let max_per_buyer = self
            .max_per_buyer
            .trim()
            .parse()
            .map_err(|_| Refusal::InvalidQuantity)?;
        let expected_on = optional(&self.expected_on, |text| text.parse().ok()).ok_or(Refusal::InvalidDate)?;
        let closes_at = moment(&self.closes_at, zone).ok_or(Refusal::InvalidDate)?;
        Ok(Terms {
            title: can(Term::Texts).then(|| self.title.clone()),
            description: can(Term::Texts).then(|| self.description.clone()),
            unit_price_cents: can(Term::Price).then_some(price),
            currency: can(Term::Price).then_some(currency),
            total_quantity: can(Term::Total).then_some(total),
            max_per_buyer: can(Term::MaxPerBuyer).then_some(max_per_buyer),
            closes_at: can(Term::Deadline).then_some(closes_at),
            expected_on: can(Term::Expected).then_some(expected_on),
        })
    }
}

/// `Some(None)` when nothing is written, `None` when it can't be read.
fn optional<T>(text: &str, read: impl Fn(&str) -> Option<T>) -> Option<Option<T>> {
    match text.trim() {
        "" => Some(None),
        text => read(text).map(Some),
    }
}

fn moment(text: &str, zone: &TimeZone) -> Option<Timestamp> {
    let local: DateTime = text.parse().ok()?;
    Some(local.to_zoned(zone.clone()).ok()?.timestamp())
}

fn price_text(cents: i64) -> String {
    format!("{}.{:02}", cents / 100, cents % 100)
}

/// The cents in `12`, `12.5` or `12,50`.
fn price(text: &str) -> Result<Option<i64>, Refusal> {
    let read = |text: &str| {
        let (whole, part) = text.split_once([',', '.']).unwrap_or((text, ""));
        let is_number = |digits: &str| digits.bytes().all(|digit| digit.is_ascii_digit());
        if whole.is_empty() || part.len() > 2 || !is_number(whole) || !is_number(part) {
            return None;
        }
        format!("{whole}{part:0<2}").parse().ok()
    };
    optional(text, read).ok_or(Refusal::InvalidPrice)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn madrid() -> TimeZone {
        TimeZone::get("Europe/Madrid").unwrap()
    }

    fn form() -> Form {
        Form {
            title: "Caixa".into(),
            price: "12,5".into(),
            total: " 40 ".into(),
            closes_at: "2027-07-10T21:00".into(),
            expected_on: "2027-08-01".into(),
            ..Form::new("2027-01-01T10:20:30Z".parse().unwrap(), &madrid())
        }
    }

    #[test]
    fn unit_a_draft_sends_everything_in_utc() {
        let terms = form().terms(PreorderStatus::Draft, &madrid()).unwrap();
        let sent = json!({
            "title": "Caixa", "description": "", "unit_price_cents": 1250, "currency": "EUR", "total_quantity": 40,
            "max_per_buyer": 1, "closes_at": "2027-07-10T19:00:00Z", "expected_on": "2027-08-01"
        });
        assert_eq!(serde_json::to_value(terms).unwrap(), sent);
    }

    #[test]
    fn unit_later_only_what_can_change_is_sent() {
        let empty = Form {
            total: String::new(),
            ..form()
        };
        let sent = |status| serde_json::to_value(empty.terms(status, &madrid()).unwrap()).unwrap();
        assert_eq!(
            sent(PreorderStatus::Closed),
            json!({ "total_quantity": null, "expected_on": "2027-08-01" })
        );
        assert_eq!(sent(PreorderStatus::Arrived), json!({ "total_quantity": null }));
        assert!(sent(PreorderStatus::Open).get("closes_at").is_none());
    }

    #[test]
    fn unit_a_new_form_closes_in_two_weeks_local_time() {
        assert_eq!(
            Form::new("2027-01-01T10:20:30Z".parse().unwrap(), &madrid()).closes_at,
            "2027-01-15T11:20"
        );
    }

    #[test]
    fn unit_what_cannot_be_read_is_named() {
        let refused = |change: fn(&mut Form)| {
            let mut form = form();
            change(&mut form);
            form.terms(PreorderStatus::Draft, &madrid()).unwrap_err()
        };
        for bad in ["x", "1.234", ",5", "-1", "1,2,3"] {
            assert_eq!(price(bad), Err(Refusal::InvalidPrice), "{bad}");
        }
        assert_eq!((price("12"), price(" ")), (Ok(Some(1200)), Ok(None)));
        assert_eq!(refused(|form| form.total = "moitas".into()), Refusal::InvalidQuantity);
        assert_eq!(
            refused(|form| form.max_per_buyer = String::new()),
            Refusal::InvalidQuantity
        );
        assert_eq!(refused(|form| form.closes_at = String::new()), Refusal::InvalidDate);
        assert_eq!(refused(|form| form.expected_on = "mañá".into()), Refusal::InvalidDate);
    }

    #[test]
    fn unit_a_preorder_comes_back_as_it_was_written() {
        let text = include_str!("../../../../contract/preorder-own.json");
        let preorder: Preorder = serde_json::from_str(text).unwrap();
        let form = Form::of(&preorder, &madrid());
        assert_eq!((form.price.as_str(), form.total.as_str()), ("120.00", "40"));
        assert_eq!(
            (form.closes_at.as_str(), form.expected_on.as_str()),
            ("2024-10-11T02:00", "2025-02-01")
        );
        let terms = serde_json::to_value(form.terms(PreorderStatus::Draft, &madrid()).unwrap()).unwrap();
        assert_eq!(terms["closes_at"], "2024-10-11T00:00:00Z");
    }
}
