# Validation du contenu XML — 0.4.1

81 tests Rust réussis, dont 11 nouvelles suites de tests de contenu XML couvrant les quatre profils. Les 120 comparaisons XSD avec xmllint restent concordantes. Formatage et Clippy strict passent. Les exécutables macOS ARM64 et Intel sont compilés en release ; cargo check avec interface et tests passe pour Windows GNU x86_64 et Linux GNU x86_64 (sans exécution native sur ces deux systèmes).

Les tests couvrent les différentes écritures du vide (balise vide, espaces, tabulations, entités, CDATA, espace insécable), les champs obligatoires par profil, les valeurs Unicode valides, les champs facultatifs, les extensions, les lignes physiques, les diagnostics bornés, les montants en devise et leurs limites, les montants nuls et non finis. Le test existant du numéro d’écriture XML vide exige désormais VALUE_REQUIRED, et non une simple indisponibilité du contrôle comptable.

Vérification manuelle dans l’application macOS 0.4.1 : un XML valide au schéma mais avec PieceRef vide affiche une erreur VALUE_REQUIRED, le champ PieceRef et la ligne physique 2. Les cumuls restent à 100/100, et le bilan de cohérence signale son indisponibilité.

## Comparaison réellement exécutée

96 XML fictifs (24 cas par profil) ont été soumis aux deux moteurs : **94 verdicts acceptation/rejet identiques**. Les deux différences sont attendues : BIC_desequilibre et COM_desequilibre sont acceptés par l’ancien moteur, mais rejetés par notre contrôle ajouté ENTRY_UNBALANCED. En trésorerie, ce déséquilibre reste une alerte.

Les champs obligatoires vides, montants en devise invalides, montants non finis et lignes nulles ont le comportement attendu dans les deux moteurs sur ce corpus. Les alertes ne sont pas identiques : nous ajoutons notamment la validation antérieure à la date comptable ; les diagnostics X historiques sur les exposants ou ModeRglt ne sont pas recopiés. Un diagnostic parent est émis une seule fois dans Rust, alors que le chemin XML→texte historique peut le répéter par ligne. Le nombre brut de messages n’est donc pas un indicateur d’équivalence.

## Méthode et limites

Référence : copie récupérée de Test Compta Demat, commit `1563a42a260e754a7543b2ee178d4300d1582db5`, version déclarée 1_00_10b. Il ne s’agit pas de l’archive binaire officielle d’une release ni d’une vérification d’une éventuelle version plus récente.

Dans Docker Debian, sans réseau pendant les analyses :

1. Validation xmllint avec le XSD extrait de l’archive historique.
2. Exécution du script original trt_xml.pl sur le XML valide.
3. Exécution du script original trt_txt.pl sur le texte produit, avec le profil correspondant.
4. Capture du verdict émis par la fonction originale faire_pdf(), puis comparaison avec le rapport Rust.

Les scripts de contrôle et conversion restent inchangés ; leurs empreintes sont vérifiées. Le banc remplace le démarrage interactif init.pl en initialisant les mêmes tables SQLite et en fournissant les arguments. Il configure le chemin d’installation dans une copie temporaire. L’adaptateur Batch.pm neutralise seulement la boîte modale d’échec et la pause, puis capture le texte destiné au rapport. Le dessin du PDF n’est pas exécuté : la tentative avec PDF::Table installé a échoué sur une incompatibilité d’API. Le verdict n’est pas réimplémenté dans cet adaptateur.

Les traces, entrées fictives, rapports, empreintes et résultats détaillés sont conservés dans [audit-fec/comparaison-xml-0.4.1](../../docs/validation/comparaison-xml.md). Aucun fichier comptable réel n’a été utilisé. L’interface historique complète, le nommage/démarrage init.pl et tous les formats anciens ne sont pas couverts par ce banc. Il ne prouve pas une équivalence universelle ou une conformité fiscale.

## Reproduction

Depuis fec-rs :

```sh
cargo build --locked --bin fec-libre
docker build -t fec-libre-reference:local scripts/reference
python3 scripts/compare_reference.py
cargo test --locked --features desktop
cargo clippy --locked --features desktop --all-targets -- -D warnings
python3 scripts/check_xml_xsd.py
```

Le comparateur échoue en cas d’exécution incomplète, de modification des scripts historiques ou de différence de verdict autre que les deux cas d’équilibre documentés. Les dépendances du conteneur sont réservées au banc ; l’application Rust n’en dépend pas.
