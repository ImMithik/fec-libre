# FEC Libre

Un moteur **Rust**, local et indépendant, pour examiner un fichier des écritures comptables (FEC). Il lit le fichier sans le modifier et explique les problèmes avec leur numéro de ligne.

**Version 0.4.1 : interface graphique et ligne de commande, FEC texte et XML depuis 2013.** Ce n’est pas une application officielle DGFiP ni une attestation de conformité fiscale. L’export PDF reste à réaliser.

## Interface graphique

Sur Mac, ouvrir `../dist/FEC Libre.app`. Déposer un FEC dans la fenêtre ou cliquer sur « Choisir un fichier ». L’analyse démarre automatiquement. Choisir au besoin le profil comptable et l’encodage, puis relancer l’analyse.

Les erreurs indiquent la ligne, le champ et le problème. Les boutons filtrent les erreurs, alertes et informations ; la recherche retrouve un numéro de ligne, un champ ou un message. Les rapports peuvent être copiés ou enregistrés en texte et JSON. L’export exige un nouveau nom de fichier pour éviter tout écrasement.

Le traitement reste local, sans envoi réseau. Il tourne en arrière-plan et peut être annulé. Les détails sont limités aux 10 000 premiers diagnostics, affichés par pages de 50 ; les compteurs couvrent toute l’analyse.

Pour compiler et lancer sur macOS, Windows ou Linux :

```sh
cargo run --locked --features desktop --bin fec-libre-gui
# Exécutable optimisé
cargo build --locked --release --features desktop
```

Windows produit `target/release/fec-libre-gui.exe`, les autres systèmes `target/release/fec-libre-gui`. Sous Linux, une session graphique X11 ou Wayland avec OpenGL et un portail de sélection de fichiers (xdg-desktop-portal et son backend) est nécessaire. Le workflow GitHub Actions compile et teste les trois systèmes et conserve leurs exécutables. Les résultats sont consultables dans [GitHub Actions](https://github.com/ImMithik/fec-libre/actions/workflows/rust.yml). Les essais automatisés ne remplacent pas une recette manuelle complète de l’interface.

Pour assembler l’application Mac après compilation : `python3 scripts/package_macos.py`. L’application locale est signée ad hoc, sans notarisation Apple.

## Archives Windows et Linux

Les exécutables 0.4.1 pour PC Intel/AMD 64 bits sont disponibles dans `../dist/` :

- Windows x86_64 — `FEC-Libre-0.4.1-windows-x86_64.zip` : extraire, puis ouvrir `FEC-Libre.exe`.
- Linux x86_64 — `FEC-Libre-0.4.1-linux-x86_64.tar.gz` : extraire, puis lancer `./FEC-Libre` ; glibc 2.36 ou ultérieure, bureau X11/Wayland et OpenGL.

La commande facultative, les licences et un mode d’emploi sont inclus. Aucun compilateur Rust n’est nécessaire. Les archives sont non signées. Linux a passé 81 tests et 136 comparaisons de rapports ; dix cas Windows ont été vérifiés sous Wine. L’interface Windows reste à tester sur un vrai PC : son essai sous Wine/Rosetta est non concluant. Voir [DISTRIBUTION.md](docs/DISTRIBUTION.md) pour le périmètre et la reconstruction.

## FEC XML

Déposer un `.xml` comme un fichier texte. Choisir le profil correspondant (BIC, COM, BAT ou BNCT). L’encodage est lu dans le XML, indépendamment du réglage destiné aux fichiers texte. Les schémas sont embarqués ; aucune connexion Internet ni installation de validateur externe n’est nécessaire.

La vue et les rapports indiquent le schéma, l’encodage détecté, le nombre de lignes comptables `<ligne>` et les erreurs avec leur ligne physique et, lorsque disponible, leur champ et colonne XML. Un XML compact peut avoir toutes ses écritures sur une seule ligne physique.

La limite XML est **64 Mio**, avec 64 niveaux d’imbrication. UTF-8, UTF-16 LE/BE, ISO-8859-1, ISO-8859-15, Windows-1252 et ASCII sont reconnus. Les DTD sont refusées. Le traitement XML se fait en mémoire et en arrière-plan ; une annulation pendant la validation prend effet à la fin de cette phase. Le fichier d’origine reste intact.

Depuis 0.4.1, le contenu XML est aussi vérifié : valeurs obligatoires non vides selon le profil, montant en devise numérique et fini, montants comptables finis, alerte sur les lignes nulles. Les champs hérités du journal ou de l’écriture sont signalés une seule fois à leur emplacement XML.

La comparaison avec les scripts historiques porte sur 96 fichiers fictifs : 94 verdicts identiques, deux différences attendues dues à notre contrôle d’équilibre supplémentaire. Voir [le bilan et la méthode](docs/VALIDATION-CONTENU-XML.md).

## Essayer en ligne de commande

Avec Rust installé, depuis ce dossier :

```sh
cargo run --locked -- ../audit-fec/corpus/txt_reference/123456789FEC20241231.txt
```

Pour son propre fichier :

```sh
cargo run --locked -- "/chemin/123456789FEC20241231.txt" --profile BIC
```

Exécutable compilé :

```sh
cargo build --release --locked
./target/release/fec-libre "/chemin/123456789FEC20241231.txt" --profile BIC
```

Sous Windows, le fichier produit est `target\release\fec-libre.exe`. La compilation et les tests ont été exécutés localement sur macOS ARM64 ; les vérifications de compilation des sources et tests ont aussi réussi pour Linux x86_64 et Windows x86_64 (sans édition de liens ni exécution). Un binaire Mac universel ARM64/Intel est produit. Le workflow du dépôt prévoit les tests natifs sur Windows, Linux et macOS, mais ces exécutions distantes ne sont pas encore confirmées.

Le rapport apparaît dans le terminal. Pour un rapport JSON :

```sh
./target/release/fec-libre "/chemin/123456789FEC20241231.txt" --format json > rapport-fec.json
```

Choisir un nom de sortie différent du fichier source : une redirection de shell vers l’entrée l’effacerait avant le démarrage du programme.

## Options

| Option | Utilité |
|---|---|
| `--profile BIC` | BIC/IS, 18 colonnes attendues ; valeur par défaut |
| `--profile COM` | BNC/BA en comptabilité commerciale, 18 colonnes |
| `--profile BAT` | BA trésorerie, 21 colonnes |
| `--profile BNCT` | BNC trésorerie, 22 colonnes |
| `--encoding utf-8` | Encodage par défaut ; BOM UTF-8 accepté |
| `--encoding windows-1252` | Sélection explicite pour un fichier dans cet encodage |
| `--encoding iso-8859-15` | Sélection explicite pour un fichier Latin-9 |
| `--format json` | Rapport structuré au lieu du texte lisible |
| `--max-diagnostics 100` | Limite des exemples détaillés ; les compteurs restent exacts |
| `--max-line-bytes 1048576` | Limite de lecture d’une ligne ; dépassement = analyse incomplète |

Aucune détection automatique approximative de l’encodage : en cas d’octets UTF-8 invalides, le rapport demande de choisir l’encodage réel. Les fins de ligne LF, CRLF et CR sont prises en charge.

## Contrôles de cette version

- Nom du fichier : neuf chiffres, FEC et date de clôture valide.
- Séparateur tabulation ou barre verticale.
- Colonnes attendues selon le profil, ordre, doublons et nombre de champs par ligne.
- Valeurs requises et vraies dates au format AAAAMMJJ.
- Nombres décimaux avec virgule, sans séparateur de milliers, signe initial facultatif.
- Paires Debit/Credit ou Montant/Sens ; préfixe du numéro de compte.
- Totaux calculés exactement, sans flottants ; compteurs et exemples d’anomalies.

Les interfaces graphique et de commande utilisent le même moteur.

## Contrôles de cohérence comptable

Les trois contrôles sont automatiques pour les FEC texte et XML :

- **Équilibre par écriture** : cumul débit/crédit par journal + numéro, même si les lignes sont dispersées. Écart exact, sans arrondi implicite. Erreur en BIC/COM ; alerte à examiner en trésorerie BAT/BNCT.
- **Chronologie** : dates de validation dans l’ordre du fichier texte ; dans chaque journal pour le XML structuré. Comparaison au jour, pas à l’heure. Les dates comptables différentes au sein d’une écriture sont signalées ; une validation antérieure à la date comptable donne une alerte.
- **Lettrage** : rapprochement par compte + auxiliaire + code, tous journaux confondus. Contrôle du solde et des dates. Les écarts restent des alertes : un lettrage partiel ou des données d’un autre exercice peuvent les expliquer.

Le rapport précise combien d’écritures et de groupes ont été contrôlés. Les données ambiguës, les montants invalides ou une lecture interrompue empêchent de publier un bilan comptable partiel. Les limites sont 100 000 groupes cumulés (écritures + lettrages), 32 Mio de clés et 4 096 octets par clé ; dépassement = analyse incomplète.

Voir [les règles détaillées et leurs limites](docs/COHERENCE.md).

## Lire les résultats

| Code de sortie | Signification |
|---|---|
| `0` | Aucune erreur dans les contrôles exécutés ; des alertes peuvent être présentes |
| `1` | Des erreurs ont été détectées |
| `2` | Analyse incomplète, format/période non pris en charge, problème de lecture/écriture ou arguments invalides |

Le JSON distingue `no_errors_detected`, `errors_detected` et `incomplete`. Un fichier XML est validé avec le schéma historique intégré correspondant au profil choisi. Des totaux manquants ne valent jamais zéro : `null` indique qu’ils ne sont pas calculables de façon fiable. Le champ `balanced` compare les cumuls, sans constituer un contrôle de régularité comptable ni provoquer un rejet.

## Différences avec Test Compta Demat

Cette version s’appuie sur l’inventaire du code historique mais **ne prétend pas le reproduire à l’identique**. Elle refuse notamment les dates impossibles, les doublons d’en-tête et les colonnes déplacées. Elle n’accepte pas les anciennes dates souples, les nombres en notation scientifique ou les signes en fin de montant. Les détails et références figurent dans [REGLES.md](docs/REGLES.md).

La comparaison complète avec une exécution du logiciel historique reste à faire. La réglementation actuelle n’a pas fait l’objet d’un audit juridique dans ce développement. Les schémas XML historiques sont conservés sans modification dans `schemas/` et validés avec Uppsala. Voir [XML.md](docs/XML.md).

## Vérifier et développer

```sh
cargo test --locked --features desktop
cargo fmt --check
cargo clippy --locked --features desktop --all-targets -- -D warnings
```

Les tests incluent les 40 cas du corpus de l’audit (28 texte et 12 XML désormais validés selon les quatre schémas), les quatre profils, les années bissextiles, les décimaux exacts, les encodages, les limites de lecture, les erreurs d’accès, les fins de ligne coupées entre blocs et plus de 50 000 diagnostics identiques.

Les attentes Rust sont enregistrées dans `tests/fixtures/expectations.json` ; elles ne sont pas présentées comme des résultats mesurés du logiciel Perl. Les fixtures sont fictives et copiées localement pour rendre les tests indépendants du dossier d’audit.

Licence CeCILL 2.1. Voir [NOTICE](NOTICE), [LICENSE](LICENSE) et la provenance dans le dossier d’audit adjacent.
