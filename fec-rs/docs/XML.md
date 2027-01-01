# XML — version 0.4.1

Le moteur utilise les quatre XSD d’origine copiés octet pour octet depuis `audit-fec/xsd/`. Leur provenance est celle de Test Compta Demat, révision 1563a42a260e754a7543b2ee178d4300d1582db5 ; voir NOTICE et LICENSE.

| Profil choisi | Schéma intégré |
|---|---|
| BIC / IS | formatA47A-I-VII-1.xsd |
| COM, BNC/BA commercial | formatA47A-I-VIII-3.xsd |
| BAT, BA trésorerie | formatA47A-I-VIII-5.xsd |
| BNCT, BNC trésorerie | formatA47A-I-VIII-7.xsd |

Le profil choisi fait autorité. `xsi:noNamespaceSchemaLocation` ne déclenche aucun accès à un fichier ou à Internet ; un nom différent du schéma choisi donne une alerte. Il n’y a pas de sélection silencieuse du profil à partir d’une URL.

La validation porte sur l’ordre, les occurrences, les choix, les champs obligatoires, les attributs, les espaces de noms et les types du XSD : date/dateTime, nombres XML, sens et compte. Le document doit avoir la racine `comptabilite` sans espace de noms. Les extensions en fin de `ligne` suivent `xs:any processContents="lax"` du schéma. Les règles propres au format texte (virgule décimale, AAAAMMJJ, etc.) ne sont pas appliquées au XML.

Les cumuls utilisent les valeurs décimales exactes, avec point ou exposant, et uniquement les lignes du chemin comptabilite/exercice/journal/ecriture/ligne. Les éléments homonymes dans des extensions ne sont pas additionnés. Les champs hérités du journal et de l’écriture sont validés à leur emplacement XML ; aucune conversion en fichier texte intermédiaire n’est effectuée.

Une erreur de schéma masque les cumuls et empêche les contrôles de cohérence comptable. `INF`, `-INF` et `NaN`, admis par xs:float, provoquent une erreur XML_NON_FINITE depuis 0.4.1 et rendent les cumuls indisponibles. Une valeur de plus de 128 caractères ou un exposant hors ±1000 rend l’analyse incomplète. Aucune ligne comptable provoque NO_DATA, même si la structure vide est admise par le schéma. Le nom FEC et la période depuis 2013 sont contrôlés comme pour le texte.

## Limites et sécurité d’entrée

- 64 Mio maximum de données XML brutes ; dépassement = XML_SIZE_LIMIT, jamais un succès.
- Lecture en mémoire, profondeur maximale 64 ; traitement dans le travailleur graphique.
- DTD refusées avant leur traitement ; entités XML prédéfinies et numériques acceptées.
- Aucun chargement de schéma externe. Les quatre schémas intégrés n’ont ni include ni import.
- Encodage déclaré : UTF-8, UTF-16LE/BE, ISO-8859-1, ISO-8859-15, Windows-1252 ou ASCII ; incohérences BOM/déclaration refusées.
- XML mal formé, erreur de lecture, encodage inconnu et limites techniques donnent un rapport incomplet, sans totaux.
- L’annulation pendant le parsing/la validation prend effet au retour de cette phase ; l’interface reste réactive.
- Les détails du validateur peuvent inclure une valeur du fichier et être en anglais. Le rapport reste local. Les dates invalides sont expliquées en français.

Le validateur est [Uppsala 0.12.4](https://docs.rs/uppsala/0.12.4/uppsala/), Rust, licence BSD-2-Clause. Ses résultats sont confrontés à xmllint/libxml2 avec `python3 scripts/check_xml_xsd.py` : 120 cas, couvrant les quatre profils, les fixtures historiques, ordre, cardinalité, dates, types numériques, alias auxiliaires, extensions et attributs. Les 120 comparaisons concordent. Cela constitue une régression ciblée, pas une preuve d’équivalence universelle ni une certification fiscale.

Le corpus de 40 cas conserve ses fichiers fictifs. Pour les 12 XML, le test utilise un nom FEC valide afin de mesurer le schéma plutôt que le nom descriptif de la fixture. Le contenu n’est pas transformé.

## Cohérence comptable depuis 0.4

Les lignes validées sont transmises au même moteur de cohérence que le texte (voir COHERENCE.md). Les champs de journal et d’écriture sont hérités par chaque ligne XML. En particulier, le lettrage XML situé sur `ecriture` s’applique à ses lignes ; les alertes obtenues doivent être examinées selon le sens de cet export. La chronologie est contrôlée par code journal (ou bloc journal si son code optionnel est absent), car le schéma regroupe les écritures par journal. Les dates sont comparées au jour civil, sans interpréter les heures ou fuseaux comme une précision disponible pour tout le fichier.

## Rapports

Le JSON ajoute `format`, `xml_encoding` et `xml_schema`. `data_lines` compte les éléments comptables `ligne`, tandis que `diagnostics[].line` indique une ligne physique du XML décodé. Le message précise aussi la colonne XML quand le validateur la fournit. `XML_SCHEMA` signale un document lu mais non conforme ; `XML_PARSE`, `XML_ENCODING`, `XML_SIZE_LIMIT` et `XML_SCHEMA_INTERNAL` rendent l’analyse incomplète.

## Contenu après validation XSD (0.4.1)

- `VALUE_REQUIRED` rejette une valeur obligatoire vide, blanche, en CDATA ou composée d’entités d’espacement. Obligations communes : EcritureNum, EcritureDate, CompteNum, CompteLib, PieceRef, PieceDate et EcritureLib. BIC/COM ajoutent JournalCode, JournalLib et ValidDate. Les dates et comptes invalides sont déjà rejetés par le XSD ; les diagnostics de contenu ne sont pas ajoutés sur un document invalide au schéma.
- Les champs du journal et de l’écriture sont contrôlés à leur emplacement, une seule fois, sans répéter la même erreur pour chaque ligne héritant de cette valeur. Les erreurs donnent le champ et sa ligne physique. Les champs optionnels vides restent autorisés selon le schéma.
- `Montantdevise` est de type xs:string dans les quatre XSD. Non vide, il doit être numérique et fini (`AMOUNT_INVALID` sinon). Le point, la virgule historique et la notation scientifique sont admis ; les milliers, underscores et signes multiples sont refusés. Les limites sont 128 caractères et un exposant de valeur absolue au plus 1000 (`AMOUNT_LIMIT`, analyse incomplète). Ce champ ne remplace jamais Debit/Credit dans les cumuls.
- `XML_NON_FINITE` est désormais une erreur pour INF/-INF/NaN dans Debit/Credit/Montant. Chaque ligne reste examinée après la première erreur ; les cumuls non fiables sont masqués.
- `DEBIT_CREDIT` avertit pour une ligne à montant nul, y compris via Montant/Sens. Le XSD interdit déjà les combinaisons simultanées Debit et Credit.
- Les extensions ne sont pas parcourues comme des lignes comptables. Aucune règle arbitraire de format n’est ajoutée à Idevise, ModeRglt, NatOp ou IdClient.

Une valeur obligatoire absente empêche le bilan de cohérence, mais ne masque pas les cumuls si les montants comptables sont interprétables. Une devise invalide ne modifie pas les cumuls de base. Une limite technique masque les totaux via le statut d’analyse incomplète.

Le banc de comparaison historique et ses limites sont décrits dans [VALIDATION-CONTENU-XML.md](VALIDATION-CONTENU-XML.md). Les diagnostics X historiques suspects (par exemple ModeRglt contrôlé comme une date, exposants numériques) ne sont pas reproduits comme des erreurs.
