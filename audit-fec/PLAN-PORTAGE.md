# Plan de portage et de validation

## Architecture proposée

Un moteur Rust indépendant reçoit le fichier et le profil, puis produit une liste de diagnostics et un bilan. L’interface graphique et les exports utilisent ce même résultat. Le moteur ne doit pas dépendre de Tk, d’une base de données ou de commandes shell pour vérifier un fichier texte.

Modules proposés :

- `input` : lecture seule en flux, encodages, fins de ligne et détection de format.
- `profiles` : définitions BIC/COM/BAT/BNCT, présence des champs et types.
- `text` : en-tête, découpage et conservation des valeurs originales.
- `xml` : validation contre les quatre schémas locaux, puis extraction structurée. Ne pas supprimer la validation XSD faute d’une bibliothèque Rust choisie ; ce choix reste à étudier.
- `rules` : contrôles indépendants, montants en décimal exact, dates et obligations de valeur.
- `report` : diagnostics structurés, agrégation et verdict ; rendu JSON/texte/PDF séparé.

Chaque diagnostic devra porter un identifiant stable, la gravité, la ligne, le champ, la description et une référence à la règle. Conserver un total exact même si l’on borne le nombre d’exemples affichés. L’entrée ne doit jamais être corrigée silencieusement sur disque.

## Deux références à ne pas confondre

**Compatibilité historique** : retrouver les comportements du commit audité, y compris les alertes et les tolérances. Les anomalies anciennes seront documentées, sans imposer leur reproduction dans le produit final.

**Règles retenues pour le nouveau logiciel** : décisions explicites sur les corrections, puis rapprochement avec les textes applicables. Les contrôles supplémentaires (ordre strict des colonnes, calendrier complet, équilibre et chronologie) ne seront pas annoncés comme une simple traduction de l’existant.

Pour chaque différence : fichier de reproduction, résultat historique mesuré, résultat Rust, justification, statut accepté/à décider. Ne jamais modifier les résultats de référence uniquement pour faire passer les tests.

## Ordre de réalisation

| Étape | Fiches | Résultat et critère de passage |
|---|---|---|
| 1. Référence reproductible | F07, F39–F42 | Exécuter le testeur isolément sur des fichiers fictifs ; fixer mode testeur, version, profil et clôture ; collecter diagnostics et verdicts |
| 2. Texte et profils | F01–F17 | Lire les quatre profils ; tester chaque colonne supprimée et chaque valeur requise vidée ; numéros de ligne corrects |
| 3. Valeurs et montants | F18–F29 | Décimaux exacts ; toutes les branches de dates/signes/sens couvertes ; écarts historiques documentés |
| 4. XML | F30–F38 | Les quatre schémas couverts ; validation XSD et conversion testées séparément ; aucune valeur héritée de la mauvaise ligne |
| 5. Bilan et exports | F39–F41 | Huit combinaisons de verdict depuis 2013, période antérieure, alertes seules ; comptes exacts des erreurs |
| 6. Robustesse et distribution | F43–F46 | Même résultat sous les trois systèmes ; source intacte ; consommation bornée ; schémas locaux ; paquets autonomes |

## Stratégie de tests

### Tests unitaires et paramétrés

Chaque fiche active de l’inventaire doit avoir au minimum un exemple accepté, un rejet ou une alerte, et un cas limite. Paramétrer les tests sur les quatre profils et sur les formats texte/XML là où ils divergent.

Pour chaque colonne : présence, absence, valeur vide, espaces seulement, valeur valide, valeur mal formée. Ne pas appliquer aux colonnes facultatives les obligations des colonnes requises. Distinguer une balise XML facultative absente d’une balise présente mais vide.

Pour les dates : bornes de mois et jour, années bissextiles 1900/2000/2024, année 1899/1900/2099/2100, zéros, dates avec heure et séparateurs multiples. Les résultats des branches Perl et ceux du XSD ne sont pas interchangeables.

Pour les montants : virgule/point selon format, milliers, signes avant/après, exposants, vide, zéro, négatif, précision élevée, valeurs très grandes. Pour XML, tester aussi les valeurs lexicales particulières de `xs:float` et ce que le traitement aval en fait.

### Tests des schémas XML

Utiliser `xsd-contraintes.json` comme inventaire, pas comme nouveau validateur. Pour chaque séquence, permuter deux enfants ; pour chaque champ obligatoire, le retirer ; pour chaque cardinalité maximale à un, dupliquer le champ. Tester toutes les branches des choix et les combinaisons interdites.

Les 12 fixtures initiales sont déjà vérifiées au niveau XSD. Compléter notamment les alias CompAux/CompteAux, les extensions `xs:any`, les journaux sans écriture, les données de trésorerie et les différences de cardinalité du numéro de compte entre schémas.

### Comparaison avec le logiciel historique

1. Utiliser une copie jetable du logiciel et du corpus : le logiciel historique transforme des fichiers de travail et conserve des journaux.
2. Fixer la révision, le mode testeur et les paramètres ; vérifier `aorte()` dont la détection dépend de chemins historiques. Vérifier les dépendances Perl/Tk, SQLite, PDF et XML avant comparaison.
3. Lancer chaque cas dans un dossier propre ; conserver rapport, logs, paramètres et erreurs d’exécution.
4. Comparer les diagnostics, leurs nombres, les champs concernés, les cumuls et le verdict. Ignorer horodatages, noms temporaires et mise en page PDF pour cette comparaison.
5. Tester chaque différence signalée dans l’inventaire, notamment les dates impossibles, les doublons, les colonnes déplacées et les sens à une position inhabituelle.

Le code de sortie seul n’est pas une preuve du verdict de conformité. Une panne de dépendance ne doit jamais être classée comme un FEC invalide.

### Tests de propriétés

- Passer de LF à CRLF ou CR conserve les diagnostics métier, pour une entrée par ailleurs identique.
- XML et texte représentant les mêmes écritures donnent des valeurs normalisées équivalentes ; les différences de contraintes d’entrée restent explicites.
- Une colonne supplémentaire ne décale pas la lecture des colonnes reconnues.
- Le résultat ne dépend pas de la taille des blocs de lecture ni de la fragmentation des événements texte XML.
- Un fichier inchangé fournit un résultat déterministe sur les trois systèmes.
- L’empreinte de l’entrée reste identique avant et après analyse, y compris en cas d’erreur.

### Tests de charge et d’environnement

Fichiers de 10 000, 1 million et 10 millions de lignes générés à la demande ; mesurer temps et mémoire avant de fixer un budget réaliste. Ajouter une ligne très longue et plus de 50 000 diagnostics identiques pour vérifier les compteurs sans conserver tous les exemples.

Tester chemins Unicode/espaces, droits de lecture, répertoire de sortie non accessible, disque plein, interruption, deux analyses simultanées et deux fichiers différents de même taille/nom. Pour XML, vérifier qu’aucun schéma distant ni entité externe n’est résolu et que profondeur/taille excessives produisent un arrêt maîtrisé.

## Définition d’un premier résultat présentable

- Moteur texte et XML avec périmètre annoncé, règles documentées et diagnostics compréhensibles.
- Tous les cas prévus pour ce périmètre exécutés, résultats historiques archivés, divergences justifiées.
- Tests automatisés sous macOS, Windows et Linux.
- Licence, crédits, code source de la version distribuée et procédure de construction disponibles.
- Rapport indiquant clairement qu’il s’agit d’un outil indépendant et que le contrôle structurel n’est pas une attestation administrative.

Aucune implémentation Rust ni validation complète du moteur historique n’est réalisée dans cet audit.
