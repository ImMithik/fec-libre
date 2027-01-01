# Validation de la version 0.4.0

70 tests réussis : 13 tests internes/interface, 21 tests de cohérence communs texte/XML, 5 CLI, 19 moteur/corpus et 12 suites XML. Formatage et Clippy strict avec desktop réussis.

Les 120 comparaisons de validation XSD avec xmllint/libxml2 restent concordantes. Les 40 fichiers du corpus initial sont conservés sans modification ; les attentes changent pour quatre cas désormais détectés par les nouveaux contrôles.

Couverture ajoutée : équilibre exact et TVA sur trois lignes, compensation globale masquant deux écritures déséquilibrées, numéros partagés entre journaux, lignes entrelacées, montants signés et Montant/Sens, dates incohérentes dans une écriture, ordre de validation, égalités de date, différences texte/XML, lettrages inter-journaux, séparation des comptes/auxiliaires/casse, lettrages partiels, paires code/date, dates antérieures ou postérieures à la clôture, dates de validation absentes, données invalides, erreur de lecture, limites d’agrégation, diagnostics tronqués, déterminisme JSON, export et rendu graphique.

Compilation release macOS ARM64 et Intel réussie ; vérification cargo check des sources et tests pour Windows GNU x86_64 et Linux GNU x86_64 réussie. Ces deux derniers systèmes n’ont pas fait l’objet d’une exécution native.

Vérification manuelle dans l’application macOS 0.4.0 : ouverture d’un FEC fictif de quatre lignes, avec des cumuls débit/crédit égaux à 200 mais deux écritures déséquilibrées. L’interface affiche bien 2 erreurs, 4 alertes (chronologie et lettrage), les lignes concernées et le bilan de 2 écritures, 3 groupes de lettrage et 4 dates contrôlées.

Périmètre et limites : [COHERENCE.md](COHERENCE.md). Ces tests ne remplacent pas une validation métier sur des exports réels anonymisés.
