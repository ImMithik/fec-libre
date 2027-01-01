// SPDX-License-Identifier: CECILL-2.1
// Rules adapted from DGFiP Test Compta Demat (Copyright 2014 DGFiP), see NOTICE.
use crate::Profile;
pub(crate) const FIELDS: [&str; 22] = [
    "JournalCode",
    "JournalLib",
    "EcritureNum",
    "EcritureDate",
    "CompteNum",
    "CompteLib",
    "CompAuxNum",
    "CompAuxLib",
    "PieceRef",
    "PieceDate",
    "EcritureLib",
    "Debit",
    "Credit",
    "EcritureLet",
    "DateLet",
    "ValidDate",
    "Montantdevise",
    "Idevise",
    "DateRglt",
    "ModeRglt",
    "NatOp",
    "IdClient",
];
pub(crate) fn names(profile: Profile) -> &'static [&'static str] {
    &FIELDS[..match profile {
        Profile::BIC | Profile::COM => 18,
        Profile::BAT => 21,
        Profile::BNCT => 22,
    }]
}
pub(crate) fn required(profile: Profile, field: &str) -> bool {
    match field {
        "EcritureNum" | "EcritureDate" | "CompteNum" | "CompteLib" | "EcritureLib" | "PieceRef"
        | "PieceDate" => true,
        "JournalCode" | "JournalLib" | "ValidDate" => {
            matches!(profile, Profile::BIC | Profile::COM)
        }
        _ => false,
    }
}
pub(crate) fn is_date(field: &str) -> bool {
    matches!(
        field,
        "EcritureDate" | "PieceDate" | "DateLet" | "ValidDate" | "DateRglt"
    )
}
