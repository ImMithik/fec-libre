// SPDX-License-Identifier: CECILL-2.1
use super::Checks;
use crate::{AccountingSummary, Profile, Report, Severity};
impl Checks {
    pub fn finish(mut self, report: &mut Report) {
        if self.limit_hit {
            report.incomplete("ACCOUNTING_LIMIT",None,"Limite des contrôles comptables atteinte : 100 000 groupes, 32 Mio de clés ou 4 096 octets par clé. Aucun bilan comptable partiel n’est validé.");
        }
        if !self.valid || !report.analysis_complete || report.data_lines == 0 {
            if report.analysis_complete && report.errors == 0 {
                report.add("ACCOUNTING_UNAVAILABLE",Severity::Warning,None,None,"Les contrôles d’équilibre, de chronologie et de lettrage n’ont pas pu être terminés avec les données disponibles.");
            }
            report.accounting = AccountingSummary {status:"unavailable".into(),reason:Some("Données incomplètes, ambiguës ou non interprétables : corrigez les erreurs d’entrée puis relancez les contrôles comptables.".into()),..Default::default()};
            return;
        }
        let treasury = matches!(report.profile, Profile::BAT | Profile::BNCT);
        for group in self.entries.values() {
            if group.debit != group.credit {
                self.pending.add(
                    "ENTRY_UNBALANCED",
                    if treasury {
                        Severity::Warning
                    } else {
                        Severity::Error
                    },
                    Some(group.first),
                    Some("EcritureNum"),
                    format!(
                        "Écriture déséquilibrée sur {} ligne(s) : débit {}, crédit {}, écart {}.{}",
                        group.rows,
                        group.debit.normalized().to_plain_string(),
                        group.credit.normalized().to_plain_string(),
                        (&group.debit - &group.credit)
                            .normalized()
                            .to_plain_string(),
                        if treasury {
                            " À examiner selon la tenue de la comptabilité de trésorerie."
                        } else {
                            ""
                        }
                    ),
                );
            }
        }
        for group in self.lettering.values() {
            if group.debit != group.credit {
                self.pending.add("LETTERING_UNBALANCED",Severity::Warning,Some(group.first),Some("EcritureLet"),format!("Lettrage non soldé dans ce compte et cet auxiliaire : écart {} sur {} ligne(s). Un lettrage partiel ou des écritures d’un autre exercice peuvent expliquer cet écart.",(&group.debit-&group.credit).normalized().to_plain_string(),group.rows));
            }
        }
        report.accounting=AccountingSummary {
            status:if self.undated>0 {"partial"} else {"completed"}.into(),
            entries_checked:self.entries.len() as u64,
            lettering_groups_checked:self.lettering.len() as u64,
            chronology_dates_checked:self.date_count,
            reason:(self.undated>0).then(||format!("{} ligne(s) sans date de validation exploitable : leur ordre chronologique n’a pas été contrôlé.",self.undated)),
        };
        report.merge_diagnostics(self.pending);
    }
}
