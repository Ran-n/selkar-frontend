/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:15:33.071484
+ Revised: 	2026/12/25 16:07:40.477976
*/

//! The texts one language has, and the words for what went wrong.

use selkar_accounts::{Failure, Refusal};

use crate::{NoticeStrings, PreorderStrings, SellingStrings, SettingsStrings, UpdateStrings};

/// One language's texts.
#[derive(Debug, PartialEq, Eq)]
pub struct Strings {
    /// What the app is for, under its name.
    pub tagline: &'static str,
    /// What happens to a sign-up, in order: a name and a sentence each.
    pub steps: [(&'static str, &'static str); 3],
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
    /// An email field.
    pub email: &'static str,
    /// A password field.
    pub password: &'static str,
    /// How long a password is.
    pub password_hint: &'static str,
    /// The field for the name others see.
    pub display_name: &'static str,
    /// Signing in: heading and button.
    pub sign_in: &'static str,
    /// Making an account: heading and button.
    pub sign_up: &'static str,
    /// Leads from signing in to making an account.
    pub to_sign_up: &'static str,
    /// Leads from making an account to signing in.
    pub to_sign_in: &'static str,
    /// The account screen.
    pub account: &'static str,
    /// What a priority account is told.
    pub priority: &'static str,
    /// Ends this sign-in.
    pub sign_out: &'static str,
    /// Ends every sign-in.
    pub sign_out_everywhere: &'static str,
    /// The heading over your shop.
    pub your_shop: &'static str,
    /// Why to have a shop.
    pub shop_pitch: &'static str,
    /// Starts the application.
    pub open_shop: &'static str,
    /// The field for the shop's name.
    pub shop_name: &'static str,
    /// The field for the shop's description.
    pub shop_description: &'static str,
    /// Sends the application.
    pub apply: &'static str,
    /// Opens something to change it.
    pub edit: &'static str,
    /// Keeps the changes.
    pub save: &'static str,
    /// Leaves the changes.
    pub cancel: &'static str,
    /// A shop waiting for an admin.
    pub pending: &'static str,
    /// A shop others see.
    pub approved: &'static str,
    /// A refused shop.
    pub rejected: &'static str,
    /// What a refused shop can do.
    pub rejected_hint: &'static str,
    /// A shop hidden for now.
    pub suspended: &'static str,
    /// The admin screen.
    pub admin: &'static str,
    /// The heading over the shops to decide about.
    pub waiting_shops: &'static str,
    /// When there are none.
    pub no_waiting_shops: &'static str,
    /// The field for the admin's reason.
    pub note: &'static str,
    /// Lets a shop publish.
    pub approve: &'static str,
    /// Refuses a shop.
    pub reject: &'static str,
    /// The heading over the account search.
    pub account_types: &'static str,
    /// Looks for an account.
    pub find: &'static str,
    /// When no account has the email.
    pub no_account: &'static str,
    /// A standard account, to an admin.
    pub is_standard: &'static str,
    /// A priority account, to an admin.
    pub is_priority: &'static str,
    /// Makes an account a priority one.
    pub give_priority: &'static str,
    /// Makes it a standard one again.
    pub take_priority: &'static str,
    /// A refused sign-in.
    pub wrong_credentials: &'static str,
    /// Too many wrong passwords.
    pub too_many_attempts: &'static str,
    /// The email has an account.
    pub email_taken: &'static str,
    /// It isn't an email address.
    pub invalid_email: &'static str,
    /// A bad display name.
    pub invalid_display_name: &'static str,
    /// A bad password.
    pub invalid_password: &'static str,
    /// Another shop has the name.
    pub name_taken: &'static str,
    /// A bad shop name.
    pub invalid_name: &'static str,
    /// A description that is too long.
    pub invalid_description: &'static str,
    /// A note that is too long.
    pub invalid_note: &'static str,
    /// Someone else changed it first.
    pub changed: &'static str,
    /// The sign-in ended.
    pub signed_out: &'static str,
    /// Anything else.
    pub went_wrong: &'static str,
    /// A title that is blank or too long.
    pub invalid_title: &'static str,
    /// A price that can't be read.
    pub invalid_price: &'static str,
    /// An impossible number of units.
    pub invalid_quantity: &'static str,
    /// A date that is missing.
    pub invalid_date: &'static str,
    /// A deadline in the past.
    pub deadline_passed: &'static str,
    /// Something settled.
    pub not_editable: &'static str,
    /// Too late.
    pub sign_ups_closed: &'static str,
    /// Too many units shared out.
    pub over_stock_refused: &'static str,
    /// Ordering too early.
    pub undecided: &'static str,
    /// A shop that can't publish.
    pub vendor_not_approved: &'static str,
    /// About this device and the app.
    pub settings: SettingsStrings,
    /// About new versions.
    pub updates: UpdateStrings,
    /// About notifications.
    pub notices: NoticeStrings,
    /// About preorders and sign-ups.
    pub preorders: PreorderStrings,
    /// For vendors.
    pub selling: SellingStrings,
}

impl Strings {
    /// What to tell the person, and what they can do about it.
    #[must_use]
    pub fn failure(&self, failure: Failure) -> &'static str {
        match failure {
            Failure::SignedOut => self.signed_out,
            Failure::Unreachable => self.unreachable_hint,
            Failure::Refused(refusal) => self.refusal(refusal),
        }
    }

    fn refusal(&self, refusal: Refusal) -> &'static str {
        match refusal {
            Refusal::WrongCredentials => self.wrong_credentials,
            Refusal::TooManyAttempts => self.too_many_attempts,
            Refusal::EmailTaken => self.email_taken,
            Refusal::InvalidEmail => self.invalid_email,
            Refusal::InvalidDisplayName => self.invalid_display_name,
            Refusal::InvalidPassword => self.invalid_password,
            Refusal::NameTaken => self.name_taken,
            Refusal::InvalidName => self.invalid_name,
            Refusal::InvalidDescription => self.invalid_description,
            Refusal::InvalidNote => self.invalid_note,
            Refusal::InvalidTitle => self.invalid_title,
            Refusal::InvalidPrice => self.invalid_price,
            Refusal::InvalidQuantity => self.invalid_quantity,
            Refusal::InvalidDate => self.invalid_date,
            Refusal::DeadlinePassed => self.deadline_passed,
            Refusal::NotEditable => self.not_editable,
            Refusal::SignUpsClosed => self.sign_ups_closed,
            Refusal::OverStock => self.over_stock_refused,
            Refusal::Undecided => self.undecided,
            Refusal::VendorNotApproved => self.vendor_not_approved,
            Refusal::Changed => self.changed,
            Refusal::NotFound | Refusal::Other => self.went_wrong,
        }
    }
}
