# Contrôles de cohérence — 0.4.0

Ces contrôles complètent la structure et les valeurs. Ils ne constituent pas une certification fiscale, une détection de fraude ou un audit comptable exhaustif.

## Principes

Une écriture est identifiée par **JournalCode + EcritureNum**. Les lignes n’ont pas besoin d’être contiguës, et un même numéro dans deux journaux ne provoque aucune fusion. En XML, un journal sans code (admis dans certains profils) reçoit une identité interne propre à son bloc. Les identifiants sont sensibles à la casse ; leurs espaces de bord suivent la normalisation existante de l’import.

Les groupes sont cumulés avec BigDecimal, sans calcul flottant ni arrondi automatique. Debit/Credit et Montant/Sens sont normalisés vers le même modèle, y compris les montants négatifs et la notation scientifique admise en XML. Les montants en devise ne se substituent pas aux montants comptables de base.

## Équilibre par écriture

`ENTRY_UNBALANCED` donne les cumuls, leur différence et la première ligne du groupe. Une compensation entre deux écritures ne masque plus leur déséquilibre. Gravité erreur pour BIC/COM, alerte pour BAT/BNCT où la présentation de trésorerie exige une appréciation du contexte.

`ENTRY_DATE_MISMATCH` est une erreur quand les dates comptables ou les dates de validation diffèrent entre les lignes portant la même identité d’écriture. Un seul diagnostic est émis par groupe, sur la première incohérence.

## Chronologie

`VALIDATION_ORDER` signale un recul de **ValidDate** par rapport à la précédente date exploitable. Le moteur ne confond pas cette date avec PieceDate ou EcritureDate. Les égalités de date sont acceptées ; les numéros ne sont pas triés numériquement et les trous de séquence ne sont pas contrôlés.

Le fichier texte est parcouru globalement, tous journaux confondus. Le XML étant structuré par journaux, la comparaison porte sur chaque journal (même code partagé entre plusieurs blocs compris), sans inventer un ordre global entre journaux. Les dates XML sont ramenées au jour civil sur quatre chiffres d’année ; les heures et fuseaux ne font pas l’objet d’un classement supplémentaire. Les dates valides XSD mais hors de cette représentation empêchent le bilan de cohérence, au lieu de produire un résultat approximatif.

`VALIDATION_BEFORE_ENTRY` signale une validation avant la date comptable. Ces deux diagnostics sont des alertes à examiner, pas des conclusions automatiques de non-conformité. Quand ValidDate est facultative et absente, le résumé indique la couverture partielle et le nombre de lignes non contrôlées.

## Lettrage

La clé est **CompteNum + CompAuxNum/CompteAuxNum + EcritureLet**, indépendamment du journal. Un même code sur deux comptes ou deux clients reste séparé. Un code absent et une date absente sont acceptés : l’absence de lettrage n’est pas une erreur.

- `LETTERING_PAIR` : un seul des champs code/date est renseigné.
- `LETTERING_BEFORE_ENTRY` : date de lettrage avant la date comptable.
- `LETTERING_DATE_MISMATCH` : dates différentes dans un même groupe (un diagnostic par groupe).
- `LETTERING_UNBALANCED` : solde non nul dans le périmètre du fichier, avec différence et nombre de lignes.

Ces diagnostics sont des alertes. Un rapprochement peut être partiel, se prolonger sur un autre exercice ou dépendre d’une reprise de soldes. Une date de lettrage postérieure à la clôture n’est donc pas rejetée. Aucun rapprochement arbitraire par libellé, montant proche ou date proche n’est tenté. Les dates d’un même code ne servent pas à découper silencieusement les groupes.

## Données insuffisantes et limites

Les diagnostics transversaux sont conservés à part jusqu’à la fin de la lecture. Une ligne non interprétable, un mapping ambigu, une date invalide nécessaire, un identifiant indispensable absent ou un montant non fini interdit de publier des déséquilibres fondés sur un sous-ensemble des données. Les erreurs de structure/valeurs restent affichées. Si aucune de ces erreurs n’explique déjà l’absence de résultat, une alerte ACCOUNTING_UNAVAILABLE est ajoutée.

Limites : 100 000 groupes d’écritures et de lettrage combinés, 32 Mio de texte de clés, 4 096 octets par clé. ACCOUNTING_LIMIT rend le rapport incomplet ; les totaux sont masqués. Ces limites ne sont pas une mesure de la mémoire totale du processus. Les limites XML existantes s’appliquent en plus.

`accounting` dans le JSON distingue `not_run`, `unavailable`, `partial` et `completed` et donne `entries_checked`, `lettering_groups_checked`, `chronology_dates_checked` et `reason`. « completed » décrit l’exécution des contrôles, pas leur réussite : un contrôle terminé peut trouver des erreurs. Le texte et l’interface affichent aussi ce résumé. Les compteurs de diagnostics incluent les résultats agrégés, même lorsque les détails sont tronqués.

## Références et décisions

Le [BOFiP sur le format FEC](https://bofip.impots.gouv.fr/bofip/9028-PGP.html/identifiant%3DBOI-CF-IOR-60-40-20-20170607) décrit la numérotation pouvant être propre à chaque journal et les champs de validation et de lettrage. L’[article A47 A-1](https://www.legifrance.gouv.fr/codes/article_lc/LEGIARTI000027804775/2026-04-29) décrit l’ordre chronologique de validation. Les niveaux de gravité et les limites techniques ci-dessus sont des choix documentés du logiciel, pas une affirmation de conformité juridique intégrale.

Les attentes de quatre fixtures historiques évoluent : `txt_annee_2100` contient désormais une incohérence entre dates d’une même écriture ; `txt_double_montant` laisse une écriture déséquilibrée de 20 ; `txt_montants_nuls` et `txt_desequilibre` produisent aussi ENTRY_UNBALANCED. Les fichiers sources de ces fixtures restent inchangés.
