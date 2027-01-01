# Vérifications de la version 0.1.0

Date : 30 décembre 2026. Environnement de travail : macOS ARM64, Rust 1.101.0.

## Réalisé

- `cargo test --locked` : 22 tests d’intégration réussis (19 moteur, 3 commande).
- Le test de corpus exécute les 40 fixtures : 28 fichiers texte avec attentes explicites et 12 XML explicitement non pris en charge.
- Suppression de chacune des colonnes sur chacun des quatre profils : diagnostic de colonne absente vérifié.
- Lecture LF/CRLF/CR avec des buffers de 1 à 15 octets et présence/absence de retour final : résultats cohérents.
- Cumul décimal de plus de 28 décimales vérifié sans arrondi flottant.
- 50 001 alertes identiques : total exact, même avec seulement deux exemples conservés.
- Fichiers absents, lecture interrompue, limite de ligne et encodage incorrect : analyse incomplète, sans faux total zéro.
- Absence de modification de l’entrée et absence de cache erroné sur nom/taille identiques.
- `cargo clippy --locked --all-targets -- -D warnings` : aucune alerte.
- `cargo fmt --check` : formatage vérifié.
- Construction optimisée macOS ARM64 et x86_64 ; assemblage d’un exécutable universel et essai natif ARM64.
- `cargo check --locked --all-targets --target x86_64-unknown-linux-gnu` : réussi.
- `cargo check --locked --all-targets --target x86_64-pc-windows-gnu` : réussi.

Après l’amélioration de l’affichage des chemins Unicode, les trois tests de commande et Clippy ont été réexécutés avec succès ; les deux exécutables Mac ont été reconstruits.

## Essai de charge

Un fichier fictif de **1 000 000 de lignes**, soit **86 000 186 octets**, a été analysé localement en **1,565 seconde** avec le binaire optimisé. Zéro erreur ; cumuls débit/crédit de 50 000 000 chacun. Il s’agit d’une mesure unique sur cette machine, sans garantie de performance. La mémoire n’a pas été mesurée.

Les données exactes de cet essai sont dans [benchmark-local.json](benchmark-local.json).

## Non réalisé

- Tests d’exécution natifs sous Windows, Linux et Mac Intel. Les vérifications croisées n’effectuent pas l’édition de liens Windows/Linux et ne remplacent pas ces tests. Le workflow GitHub prévoit ces exécutions mais n’a pas été envoyé ni exécuté à distance.
- Comparaison de bout en bout avec le logiciel Perl historique : la vérification locale des dépendances échoue sur `Tk.pm`, absent. Aucune équivalence complète n’est revendiquée.
- Interface graphique, validation XML/XSD par le moteur Rust, export PDF, signature de distribution/notarisation et publication.
- Vérification réglementaire actuelle, contrôles comptables globaux, tests indépendants par des professionnels.
