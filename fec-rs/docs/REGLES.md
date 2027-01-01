# Périmètre des règles — version 0.4.1

Référence de lecture : Test Compta Demat, commit `1563a42a260e754a7543b2ee178d4300d1582db5`. La matrice F01–F46 est dans `audit-fec/INVENTAIRE.md` à la racine du dossier de travail. Cette version ne propose pas de mode « équivalence historique » : une comparaison ciblée du chemin XML a été exécutée sur 96 cas (voir VALIDATION-CONTENU-XML.md), sans preuve d’équivalence générale.

## Règles adaptées et décisions explicites

| Référence audit | Implémentation actuelle | Différence ou limite |
|---|---|---|
| F01 | Neuf chiffres + FEC (casse indifférente) + date calendaire + extension facultative non vide | Plus strict que l’expression historique ; contrôle de forme, pas de validation du SIREN par registre ou clé |
| F02–F04 | Tabulation/barre, LF/CRLF/CR, UTF-8/BOM ou encodage explicite | Avant 2013 et UTF-16 hors périmètre ; pas de suppression silencieuse de NUL |
| F05–F11 | 18/21/22 colonnes ; ordre du profil, noms insensibles à la casse, doublons rejetés | Ordre strict et doublons systématiques ajoutés ; alias accentués/nettoyage historique non repris ; pas de ZFICTIFZ |
| F12–F15 | Fichier vide, en-tête seul, lignes vides, largeur différente, caractères de contrôle | Espaces Unicode aux bords des cellules retirés ; espaces insécables internes conservés et refusés dans les nombres ; tabulation dans un fichier à barres refusée |
| F16–F17 | Valeurs requises selon le profil | E/O/V regroupés en erreurs à code stable ; toutes les colonnes restent requises même si une valeur peut être vide |
| F18 | Compte commençant par trois chiffres ; suffixe libre en texte | Alerte, pas erreur bloquante, comme la branche texte historique |
| F19–F22 | Champ monétaire vide = zéro ; montant décimal exact ; virgule ; signe initial optionnel | Pas d’exposant, signe final, ponctuation isolée ou signes multiples ; limite technique de 128 caractères signalée « analyse incomplète » |
| F23–F26 | Toute date renseignée doit être AAAAMMJJ et calendaire | Correction des dates impossibles ; pas de dates composées de zéros, dates souples ou heures ; pas d’alerte arbitraire pour l’année 2100 |
| F27–F28 | Alerte si deux côtés nuls/non nuls ; Montant/Sens reconnu indépendamment de la position | Le choix de colonnes doit être exclusif et complet ; sens D/d/C/c/+1/-1 ; aucun fichier intermédiaire modifié |
| F29 | Cumuls exacts, comparaison informative | Le total global reste informatif ; les déséquilibres par écriture sont contrôlés depuis 0.4 ; pas d’arrondi à deux décimales imposé ; total absent en cas de ligne/valeur monétaire non interprétable |
| F30–F38 | Depuis 0.4.1 : quatre XSD XML embarqués, encodages, cumuls et contenu obligatoire/numérique | Voir XML.md ; 120 comparaisons XSD et 96 comparaisons de la chaîne historique |
| F39–F41 | Rapport structuré, comptes exacts, exemples bornés, verdict indépendant des logs | Aucun PDF ; erreurs techniques séparées ; pas de simple copie des phrases administratives de conformité |
| F42 | Bibliothèque autonome + commande | Alpage, imports ALTO, LDAP/PostgreSQL et interface Tk exclus |
| F43–F46 | Ordre/doublons, lecture seule, flux borné et absence de cache par nom/taille | Depuis 0.4 : équilibre par écriture, chronologie de validation et lettrage ; voir COHERENCE.md. Contrôle des trous de numérotation et cohérence des devises non implémentés ; audit comptable global exclu |

## Valeurs requises

Pour tous les profils : `EcritureNum`, `EcritureDate`, `CompteNum`, `CompteLib`, `PieceRef`, `PieceDate`, `EcritureLib`.

Pour BIC/COM en plus : `JournalCode`, `JournalLib`, `ValidDate`.

Les autres champs peuvent être vides. Les dates optionnelles non vides sont néanmoins contrôlées. `DateRglt` et `ModeRglt` n’ont pas d’obligation de valeur ajoutée dans ce prototype texte ; cette décision provient de la branche historique auditée et devra être rapprochée du référentiel retenu avant toute annonce de conformité.

## Codes de diagnostic

| Codes | Gravité / effet |
|---|---|
| FILENAME, DELIMITER, FILE_EMPTY, NO_DATA | Erreur d’entrée/structure ; séparateur non interprétable interrompt l’analyse |
| HEADER_EMPTY, HEADER_DUPLICATE, COLUMN_MISSING, COLUMN_ORDER, AMOUNT_COLUMNS | Erreur d’en-tête ; mapping ambigu : contenu des lignes non interprété, totaux indisponibles |
| COLUMN_COUNT, ROW_EMPTY, CONTROL_CHARACTER | Erreur de ligne ; cette ligne est ignorée pour le contenu et tous les totaux sont masqués |
| VALUE_REQUIRED, DATE_INVALID, AMOUNT_INVALID, SENS_INVALID | Erreur de valeur |
| ACCOUNT_PREFIX, DEBIT_CREDIT | Alerte, ne provoque pas seule le code de sortie 1 |
| COLUMN_EXTRA | Information ; aucune vérification métier du contenu de cette colonne |
| CONFIG, INPUT_IO, INPUT_READ, ENCODING, ENCODING_UNSUPPORTED, HEADER_UNREADABLE, FORMAT_UNSUPPORTED, PERIOD_UNSUPPORTED, COLUMN_LIMIT, AMOUNT_LIMIT | Analyse incomplète, code 2 |

La gravité est une décision de ce jeu de règles versionné. `analysis_complete` signifie que le parcours du format pris en charge s’est achevé sans limite technique ; une structure incorrecte peut empêcher certains contrôles de valeurs. Il ne signifie jamais que tous les contrôles comptables ou fiscaux possibles sont couverts.

## Répartition du code

- `input.rs` : décodeur et lignes physiques bornées.
- `profiles.rs` : noms de colonnes et obligations de valeur.
- `values.rs` : dates et décimaux.
- `text.rs` : lecture, application des règles et totaux.
- `model.rs` : diagnostics, compteurs, verdict et rendu texte.
- `main.rs` : arguments et sérialisation JSON.

Les cumuls utilisent BigDecimal, sans conversion flottante. Les messages du moteur texte ne reproduisent pas les libellés ou montants sensibles du fichier. Les détails du validateur XML peuvent inclure une valeur rejetée. Le nom du fichier et les noms de colonnes peuvent apparaître dans le rapport local.

## XML (depuis 0.3)

Les règles propres au format XML et la validation XSD sont décrites dans [XML.md](XML.md).
