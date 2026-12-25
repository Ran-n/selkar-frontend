/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 15:46:31.896335
+ Revised: 	2026/12/25 17:58:48.586000
*/

//! The texts about notifications.

use selkar_notifications::NotificationKind;

use crate::fill;

/// One kind's words: in the first, `{0}` is the preorder's title and `{1}` the units you get now.
#[derive(Debug, PartialEq, Eq)]
pub struct KindStrings {
    /// What happened, in the list and on the phone.
    pub said: &'static str,
    /// What it is called where it is turned on and off.
    pub name: &'static str,
}

/// The texts about notifications.
#[derive(Debug, PartialEq, Eq)]
pub struct NoticeStrings {
    /// The screen, and the bell.
    pub notices: &'static str,
    /// The bell with some unread.
    pub unread: &'static str,
    /// An empty list.
    pub none: &'static str,
    /// Marks every entry read.
    pub read_all: &'static str,
    /// Marks an unread entry for screen readers.
    pub new: &'static str,
    /// A kind the app doesn't know.
    pub other: &'static str,
    /// The heading over the choice.
    pub push_heading: &'static str,
    /// What the choice is about.
    pub push_hint: &'static str,
    /// You get all the units you asked for.
    pub granted: KindStrings,
    /// You get some of them.
    pub granted_partly: KindStrings,
    /// You get none.
    pub refused: KindStrings,
    /// You get another number of units than before.
    pub share_changed: KindStrings,
    /// The shop cancelled your sign-up.
    pub sign_up_cancelled: KindStrings,
    /// The shop ordered your units.
    pub ordered: KindStrings,
    /// They are at the shop.
    pub arrived: KindStrings,
    /// The preorder won't happen.
    pub preorder_cancelled: KindStrings,
    /// Your preorder closed itself.
    pub sign_ups_closed: KindStrings,
    /// A buyer of yours declined.
    pub declined: KindStrings,
    /// Your shop may publish.
    pub shop_approved: KindStrings,
    /// Your application was refused.
    pub shop_rejected: KindStrings,
    /// Your shop was hidden.
    pub shop_suspended: KindStrings,
    /// A shop waits for an admin.
    pub new_application: KindStrings,
}

impl NoticeStrings {
    /// What happened, about the preorder with that title and with that many units.
    #[must_use]
    pub fn said(&self, kind: NotificationKind, (title, units): (&str, &str)) -> String {
        self.of(kind)
            .map_or_else(|| self.other.into(), |texts| fill(texts.said, &[title, units]))
    }

    /// What the kind is called.
    #[must_use]
    pub fn name(&self, kind: NotificationKind) -> &'static str {
        self.of(kind).map_or(self.other, |texts| texts.name)
    }

    /// The words of a kind, if the app knows it.
    #[must_use]
    pub fn of(&self, kind: NotificationKind) -> Option<&KindStrings> {
        Some(match kind {
            NotificationKind::Granted => &self.granted,
            NotificationKind::GrantedPartly => &self.granted_partly,
            NotificationKind::Refused => &self.refused,
            NotificationKind::ShareChanged => &self.share_changed,
            NotificationKind::SignUpCancelled => &self.sign_up_cancelled,
            NotificationKind::Ordered => &self.ordered,
            NotificationKind::Arrived => &self.arrived,
            NotificationKind::PreorderCancelled => &self.preorder_cancelled,
            NotificationKind::SignUpsClosed => &self.sign_ups_closed,
            NotificationKind::Declined => &self.declined,
            NotificationKind::ShopApproved => &self.shop_approved,
            NotificationKind::ShopRejected => &self.shop_rejected,
            NotificationKind::ShopSuspended => &self.shop_suspended,
            NotificationKind::NewApplication => &self.new_application,
            NotificationKind::Other => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::Lang;

    #[test]
    fn unit_every_kind_has_its_own_words() {
        for lang in Lang::ALL {
            let texts = &lang.strings().notices;
            let said: HashSet<_> = NotificationKind::ALL
                .map(|kind| texts.said(kind, ("Caixa", "2")))
                .into();
            let names: HashSet<_> = NotificationKind::ALL.map(|kind| texts.name(kind)).into();
            assert_eq!((said.len(), names.len()), (14, 14), "{lang:?}");
            let changed = texts.said(NotificationKind::ShareChanged, ("Caixa", "2"));
            assert!(changed.contains("Caixa") && changed.contains('2'));
            assert_eq!(texts.said(NotificationKind::Other, ("Caixa", "")), texts.other);
        }
    }
}
