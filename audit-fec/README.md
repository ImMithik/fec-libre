# Audit de Test Compta Demat pour un portage Rust

Une base complète des sources et de l’historique récupérable est disponible. L’inventaire contient **46 fiches** de contrôles, traitements et améliorations proposées, avec les tests à prévoir. Ce n’est pas un décompte de 46 règles fiscales actives.

## Provenance et limites

Récupération le 30 décembre 2026. Le dépôt `https://github.com/DGFiP/Test-Compta-Demat` répondait 404 via l’API et l’archive ; Git ne permettait pas le clonage public. Cela ne permet pas de conclure pourquoi il est inaccessible.

Sources de remplacement utilisées :

- [DISIC/Test-Compta-Demat](https://github.com/DISIC/Test-Compta-Demat), clone complet initial avec historique et tags disponibles.
- [vcabaret/Test-Compta-Demat](https://github.com/vcabaret/Test-Compta-Demat), branche master au commit `1563a42a260e754a7543b2ee178d4300d1582db5`, daté du 18 novembre 2021.
- [compta-demat/Test-Compta-Demat](https://github.com/compta-demat/Test-Compta-Demat), branche master au commit de fusion `b7b75623526ba7c865a8cb05fbbaa26741caba08`, daté du 10 juin 2025.

**Les arbres de fichiers des deux dernières révisions sont identiques**, vérification Git effectuée. La date de fusion de 2025 n’indique donc pas une nouvelle version du code. Le fichier `Version_Alto2.txt` porte `1_00_10b`. Le tag officiel `1.00.10b` n’a pas été récupéré : ne pas assimiler cette vérification au contrôle de l’archive officielle de la release.

Le dépôt de travail est localement dans `upstream-test-compta-demat/` (exclu de Git), positionné sur `1563a42` sans modification des sources. Il est non tronqué et contient 63 commits accessibles sur l’ensemble des références récupérées. `git fsck --full` n’a signalé aucune erreur. Le bundle Git local `sources-completes.bundle` (exclu de Git) conserve les 17 références récupérées avec leur historique complet ; `git bundle verify` a réussi. Les pièces jointes de releases, tickets, commentaires et éventuelles références absentes des copies ne font pas partie de cette sauvegarde.

Le [manifeste](provenance.json) conserve révisions, arbres, remotes, références et empreintes SHA-256 des fichiers suivis.

## Livrables

- [Inventaire lisible](INVENTAIRE.md) : observation, statut, source avec ligne et tests pour chaque fiche.
- [Inventaire CSV](controles.csv) et [JSON](controles.json) : mêmes 46 fiches pour suivre le futur travail.
- [Plan de portage et de validation](PLAN-PORTAGE.md).
- [Champs par profil](champs-profils.csv) : 83 définitions extraites des quatre SQL, avec les différences NOT NULL/DEFAULT. Ce nombre inclut les champs internes `ecr_type`, pas uniquement les colonnes FEC attendues.
- [Schémas XML extraits](xsd/) et [structure complète des contraintes](xsd-contraintes.json), avec séquences, choix et cardinalités.
- [Corpus fictif et attentes](corpus/cas.json) : 40 fichiers, dont 28 texte et 12 XML. Les identifiants sont inventés pour les tests ; aucune comptabilité réelle n’a été utilisée.
- [Résultats de vérification XSD](verification-xsd.json) : quatre exemples valides et huit exemples invalides, contrôlés avec le `xmllint` local contre les schémas récupérés.

## Ce que l’examen révèle

1. Les contrôles dépendent du profil : BIC/IS, BNC/BA en comptabilité commerciale, BA trésorerie et BNC trésorerie.
2. Il faut distinguer colonne absente, valeur absente, erreur de format et simple alerte. Le verdict final combine ces informations ; le compteur local des erreurs ne suffit pas.
3. Le contrôle de déséquilibre total débit/crédit est commenté. Les cumuls sont néanmoins affichés.
4. Dans le chemin texte, les dates sont vérifiées avec des expressions et des bornes partielles : un 30 février peut franchir cette vérification. La validation XML est différente, grâce aux XSD.
5. Le fichier plat refuse le point décimal ; le XML le traite avant conversion. Un parseur unique appliquant aveuglément les mêmes règles aux deux formats serait incorrect.
6. Certaines tolérances, conversions et différences XML/texte doivent être caractérisées avant de choisir de les conserver ou de les corriger.

## Niveau de vérification

L’inventaire repose sur une lecture statique des chemins du testeur, des schémas SQL et des quatre XSD. Les commentaires ont été comparés aux branches actives : une règle commentée n’est pas présentée comme active. La partie historique d’alimentation ALTO, les imports anciens et les bibliothèques externes ne sont pas audités exhaustivement.

**État lors de l’inventaire initial : l’application Perl complète n’avait pas été exécutée et aucun moteur Rust n’était encore écrit.** Les attentes du corpus texte restent des hypothèses fondées sur le code. Les 12 vérifications XML couvrent uniquement l’étape XSD, pas le verdict de toute l’application. Depuis la version Rust 0.4.1, une comparaison ciblée des scripts XML puis texte a été exécutée sur 96 cas : [rapport](../docs/validation/comparaison-xml.md). Elle ne constitue pas un essai de l’interface complète.

Il ne s’agit pas d’une validation de la réglementation actuelle : le futur mode normatif nécessitera un rapprochement séparé avec les textes applicables.

## Licence

Le README annonce CeCILL 2.1 ; les textes français et anglais sont bien présents dans `src/testeur/`. Les mentions DGFiP figurent dans les scripts Perl. Une adaptation de ces sources devra conserver les mentions et respecter les conditions de distribution de cette licence. Les copies extraites des XSD proviennent de l’archive du dépôt ; vérifier les éventuelles conditions spécifiques des ressources et composants tiers avant publication. Les exécutables et DLL historiques sont archivés, mais ne sont pas proposés comme dépendances du portage Rust.

## Reproduire et restaurer

Depuis la racine du dossier de travail :

```sh
python3 audit-fec/construire_inventaire.py
python3 audit-fec/preparer_corpus.py
```

Le second script emploie `/usr/bin/xmllint` sur ce Mac et échoue si les 12 résultats XSD ne correspondent pas aux attentes. Il ne lance pas les programmes Perl.

Pour restaurer la sauvegarde dans un nouveau dossier :

```sh
git clone audit-fec/sources-completes.bundle restauration-fec
git -C restauration-fec switch --detach 1563a42a260e754a7543b2ee178d4300d1582db5
```

La branche `master` historique de DISIC reste dans la sauvegarde ; la commande de positionnement explicite ci-dessus sélectionne bien la révision analysée.
