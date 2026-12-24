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
            "status_not_allowed" | "already_vendor" => Self::Changed,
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
            ("status_not_allowed", Refusal::Changed),
            ("already_vendor", Refusal::Changed),
            ("not_found", Refusal::NotFound),
            ("something_new", Refusal::Other),
        ];
        for (code, refusal) in codes {
            assert_eq!(Refusal::from_code(code), refusal, "{code}");
        }
    }
}
