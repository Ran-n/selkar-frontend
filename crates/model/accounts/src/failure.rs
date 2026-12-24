/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:32.539409
+ Revised: 	2026/12/24 15:36:24.373951
*/

//! What can go wrong with a request.

/// The system's store refused; the text is for the log.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("the credential store failed: {0}")]
pub struct StoreFailure(pub String);

/// Why a request came to nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The sign-in has ended.
    SignedOut,
    /// No answer, or one that isn't Selkar's.
    Unreachable,
    /// The server said no.
    Refused(Refusal),
}

/// What the server said no to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Email or password is wrong.
    WrongCredentials,
    /// Too many wrong passwords.
    TooManyAttempts,
    /// The email has an account already.
    EmailTaken,
    /// It isn't an email address.
    InvalidEmail,
    /// The display name is blank or too long.
    InvalidDisplayName,
    /// The password is too short.
    InvalidPassword,
    /// Another shop has the name.
    NameTaken,
    /// The shop's name is blank or too long.
    InvalidName,
    /// The description is too long.
    InvalidDescription,
    /// The note is too long.
    InvalidNote,
    /// The title is blank or too long.
    InvalidTitle,
    /// It isn't a price.
    InvalidPrice,
    /// It isn't a possible number of units.
    InvalidQuantity,
    /// It isn't a date.
    InvalidDate,
    /// Sign-ups would end before they start.
    DeadlinePassed,
    /// That can't change any more.
    NotEditable,
    /// It is too late to sign up.
    SignUpsClosed,
    /// There aren't that many units.
    OverStock,
    /// Some sign-ups have no answer yet.
    Undecided,
    /// The shop isn't approved.
    VendorNotApproved,
    /// Things changed meanwhile, such as another admin deciding first.
    Changed,
    /// There is no such thing.
    NotFound,
    /// Anything this version of the app doesn't know.
    Other,
}

impl Refusal {
    /// The refusal behind a code of the API (`docs/api.md` in the backend).
    #[must_use]
    pub fn from_code(code: &str) -> Self {
        match code {
            "wrong_credentials" => Self::WrongCredentials,
            "too_many_attempts" => Self::TooManyAttempts,
            "email_taken" => Self::EmailTaken,
            "invalid_email" => Self::InvalidEmail,
            "invalid_display_name" => Self::InvalidDisplayName,
            "invalid_password" => Self::InvalidPassword,
            "name_taken" => Self::NameTaken,
            "invalid_name" => Self::InvalidName,
            "invalid_description" => Self::InvalidDescription,
            "invalid_note" => Self::InvalidNote,
            "invalid_title" => Self::InvalidTitle,
            "invalid_price" => Self::InvalidPrice,
            "invalid_quantity" => Self::InvalidQuantity,
            "invalid_date" => Self::InvalidDate,
            "deadline_passed" => Self::DeadlinePassed,
            "not_editable" => Self::NotEditable,
            "sign_ups_closed" => Self::SignUpsClosed,
            "over_stock" => Self::OverStock,
            "undecided" => Self::Undecided,
            "vendor_not_approved" => Self::VendorNotApproved,
            "status_not_allowed"
            | "already_vendor"
            | "wrong_preorder_status"
            | "reservation_settled"
            | "priority_in_full" => Self::Changed,
            "not_found" => Self::NotFound,
            _ => Self::Other,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_every_code_of_the_api_has_its_refusal() {
        let codes = [
            ("wrong_credentials", Refusal::WrongCredentials),
            ("too_many_attempts", Refusal::TooManyAttempts),
            ("email_taken", Refusal::EmailTaken),
            ("invalid_email", Refusal::InvalidEmail),
            ("invalid_display_name", Refusal::InvalidDisplayName),
            ("invalid_password", Refusal::InvalidPassword),
            ("name_taken", Refusal::NameTaken),
            ("invalid_name", Refusal::InvalidName),
            ("invalid_description", Refusal::InvalidDescription),
            ("invalid_note", Refusal::InvalidNote),
            ("invalid_title", Refusal::InvalidTitle),
            ("invalid_price", Refusal::InvalidPrice),
            ("invalid_quantity", Refusal::InvalidQuantity),
            ("invalid_date", Refusal::InvalidDate),
            ("deadline_passed", Refusal::DeadlinePassed),
            ("not_editable", Refusal::NotEditable),
            ("sign_ups_closed", Refusal::SignUpsClosed),
            ("over_stock", Refusal::OverStock),
            ("undecided", Refusal::Undecided),
            ("vendor_not_approved", Refusal::VendorNotApproved),
            ("status_not_allowed", Refusal::Changed),
            ("wrong_preorder_status", Refusal::Changed),
            ("reservation_settled", Refusal::Changed),
            ("priority_in_full", Refusal::Changed),
            ("already_vendor", Refusal::Changed),
            ("not_found", Refusal::NotFound),
            ("something_new", Refusal::Other),
        ];
        for (code, refusal) in codes {
            assert_eq!(Refusal::from_code(code), refusal, "{code}");
        }
    }
}
