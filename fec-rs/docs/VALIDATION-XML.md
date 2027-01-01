# Validation XML — version 0.3.0

- 45 tests réussis : 10 interface/état/export, 4 CLI, 19 moteur/corpus et 12 suites XML.
- Formatage et Clippy strict avec desktop : réussis.
- 120 cas comparés à xmllint/libxml2 : mêmes décisions de validation XSD sur les quatre profils.
- Les quatre fichiers XSD intégrés sont identiques aux copies de l’audit.
- Compilation release macOS ARM64 et Intel ; assemblage universel.
- Vérification des sources et tests avec cargo check pour Windows GNU x86_64 et Linux GNU x86_64 : réussie, sans exécution native sur ces deux systèmes.
- Tests XML : structures, ordre, occurrences, comptes, dates, alias auxiliaires, extensions, montants exacts, notation scientifique, montants non finis, encodages, BOM contradictoire, DTD, entités, profondeur, taille maximale, lecture interrompue, positions, diagnostics bornés, changement de profil et absence de modification de la source.

Les limites et le périmètre exact figurent dans [XML.md](XML.md). Les rapports historiques 0.1/0.2 décrivent les versions précédentes.

Essai de la fenêtre macOS 0.3.0 : ouverture native d’un XML fictif avec date impossible, affichage du schéma VII-1, de deux lignes comptables et de l’erreur EcritureDate, ligne 2, colonne 278, en français.
