/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:22:07.394497
+ Revised: 	2026/12/24 12:22:07.394497
*/

//! The texts themselves.

use crate::Strings;

pub(crate) static ENGLISH: Strings = Strings {
    tagline: "Sign up for preorders and follow them until they arrive.",
    checking: "Connecting…",
    connected: "Connected",
    unreachable: "Can't reach the server",
    unreachable_hint: "Check your internet connection and try again.",
    retry: "Retry",
};

pub(crate) static GALICIAN: Strings = Strings {
    tagline: "Anótate ás reservas e ségueas ata que cheguen.",
    checking: "Conectando…",
    connected: "Conectado",
    unreachable: "Non se pode conectar co servidor",
    unreachable_hint: "Comproba a túa conexión a internet e téntao de novo.",
    retry: "Tentar de novo",
};
