# FEC Libre
## Proposition d’évaluation à la DGFiP

**Version 0.4.1 · 1er janvier 2027**

Projet indépendant porté par **BSSAS**
Contact : **bernard.simeon.mt@gmail.com**

### Un vérificateur FEC accessible sur trois systèmes

FEC Libre propose une interface native en Rust pour ouvrir un fichier des écritures comptables, comprendre les anomalies détectées et enregistrer un rapport. L’objectif est de faciliter l’accès à ces contrôles sur macOS, Windows et Linux, en conservant un traitement local des données.

Le projet s’appuie sur l’étude des sources historiques de Test Compta Demat et conserve les quatre schémas XML d’origine. Il est proposé comme contribution libre à évaluer avec les équipes compétentes de la DGFiP.

**Demande :** identifier l’équipe responsable, organiser une démonstration de 20 à 30 minutes et convenir d’un corpus fictif ainsi que de critères d’évaluation communs. Aucun transfert, achat, engagement de maintenance ou adoption n’est présumé.

FEC Libre n’est pas un logiciel officiel, agréé ou validé par la DGFiP. Il ne délivre pas d’attestation de conformité fiscale.

[Dépôt public et documentation](https://github.com/ImMithik/fec-libre) · [Téléchargements de la version 0.4.1](https://github.com/ImMithik/fec-libre/releases/tag/v0.4.1)

---

## 1. Utilisation et périmètre

### Un parcours simple

1. Déposer un FEC texte ou XML, ou le choisir avec le sélecteur.
2. Vérifier le profil comptable et, pour le texte, l’encodage.
3. Lire les erreurs, alertes et informations ; filtrer ou rechercher une ligne.
4. Exporter un rapport texte ou JSON pour corriger le fichier dans le logiciel comptable d’origine.

Le fichier d’entrée est lu sans modification. L’analyse se déroule localement, sans transmission à un serveur. L’interface et le moteur sont écrits en Rust ; l’interface utilise egui/eframe, sans couche HTML ou JavaScript.

### Contrôles disponibles

FEC texte à tabulations ou barres verticales et FEC XML ; profils BIC, COM, BAT et BNCT ; exercices depuis 2013. Contrôles de structure et de champs obligatoires, dates, montants, contenu XML, équilibre par écriture, chronologie et lettrage. Les gravités peuvent dépendre du profil et sont documentées.

Les quatre XSD historiques sont embarqués sans modification. Les montants comptables sont traités en décimal exact. Les diagnostics indiquent leur ligne et leur champ quand ces informations sont disponibles. Le XML est limité à 64 Mio et 64 niveaux d’imbrication ; les DTD sont refusées.

### Limites fonctionnelles

Pas d’export PDF depuis l’application, pas de prise en charge des exercices antérieurs à 2013, pas d’audit exhaustif des doublons, des trous de numérotation, des devises ou de la fraude. Les contrôles ne prouvent ni la sincérité des écritures ni la conformité fiscale complète. L’accessibilité et l’ergonomie doivent encore être évaluées avec des utilisateurs.

---

## 2. Éléments de validation

### Tests du moteur

**81 tests Rust** réussis sur le Mac de développement et dans un conteneur Linux Debian 12 x86_64 : interface et fonctions internes, moteur texte, commande, XML et cohérence comptable. **120 comparaisons XSD** réussies entre Uppsala et xmllint. Ces nombres décrivent des essais précis ; ils ne constituent pas une certification.

Les tests automatisés et les compilations ont également réussi sur les machines Windows, macOS et Linux de GitHub Actions. [Consulter les résultats](https://github.com/ImMithik/fec-libre/actions/runs/53118069611). La CI Windows utilise MSVC ; l’archive publiée utilise GNU/MinGW et ses vérifications de distribution décrites ci-dessous.

### Comparaison historique : 94 verdicts identiques sur 96

Le corpus contient 96 XML fictifs, soit 24 par profil. Les verdicts acceptation/rejet concordent pour 94 fichiers. Les deux différences sont BIC_desequilibre et COM_desequilibre : le contrôle supplémentaire d’équilibre par écriture rejette ces fichiers dans FEC Libre alors que le moteur historique les accepte.

Le banc exécute xmllint puis les scripts historiques trt_xml.pl et trt_txt.pl, dont les empreintes sont vérifiées. Il initialise SQLite, fournit le profil et neutralise les interactions modales. Le dessin du PDF historique est remplacé par une capture de texte ; le calcul du verdict est conservé.

La référence est la révision récupérée 1563a42a260e754a7543b2ee178d4300d1582db5. Ce n’est ni un essai de l’interface historique complète, ni une comparaison avec l’exécutable officiel distribué. Les résultats ne démontrent pas une équivalence universelle.

### Plateformes : distinguer compilation et usage réel

| Plateforme | Vérifications réalisées | Reste à vérifier |
|---|---|---|
| macOS | Application universelle Intel/ARM construite ; interface essayée sur le Mac de développement | Autre architecture matérielle ; notarisation et installation chez des tiers |
| Linux x86_64 | 81 tests ; 136 rapports comparés à macOS ; lancement sous Xvfb/Mesa pendant 10 secondes | Bureau réel, sélecteur de fichiers, glisser-déposer et parcours complet |
| Windows x86_64 | Exécutables construits ; 10 cas de commande sous Wine, rapports comparés à macOS | Interface et installation sur un vrai Windows ; essai graphique Wine non concluant |

Les 146 comparaisons de distribution portent sur les rapports complets et les codes de sortie, en neutralisant uniquement le chemin du fichier. Les empreintes des fichiers vérifient qu’ils sont restés intacts. Les environnements Linux et Wine sont conteneurisés sur le Mac ARM. Les essais ne remplacent pas une recette sur les postes des utilisateurs.

---

## 3. Sources, licence et proposition de collaboration

### Une base consultable et vérifiable

Le dépôt public comprend le code Rust, Cargo.lock, les tests fictifs, les scripts de construction et de comparaison, les résultats synthétiques, l’inventaire historique et les notices de licence. Les sauvegardes volumineuses et les journaux contenant des chemins locaux sont exclus du dépôt public.

Le projet est distribué sous CeCILL 2.1 ; les attributions DGFiP sont conservées. Les dépendances gardent leurs propres licences, regroupées avec les sources ; la police Inter est sous OFL. Le développement a été réalisé avec l’assistance d’OpenAI Codex. Les sources correspondantes doivent accompagner les modalités de diffusion des exécutables.

### Étapes proposées avec la DGFiP

1. Présenter l’application et ses limites à un interlocuteur métier et technique.
2. Valider ensemble un corpus de référence entièrement fictif et les gravités attendues.
3. Examiner les différences de règles, les conditions de réutilisation et les exigences de sécurité et d’accessibilité.
4. Effectuer une recette sur de vrais postes Windows, Linux et macOS, puis décider d’une expérimentation limitée.
5. Définir les responsabilités de maintenance, les contributions et la diffusion avant toute adoption institutionnelle.

BSSAS propose une contribution ouverte à l’examen ; aucun niveau de service, financement ou calendrier de prise en charge n’est engagé à ce stade.

### Pièces et références

Dans le dépôt : README.md ; docs/validation/README.md ; docs/validation/comparaison-xml.json ; fec-rs/docs/REGLES.md ; audit-fec/provenance.json ; LICENSE.fr.txt ; NOTICE. Le scénario de démonstration et le courriel d’accompagnement figurent dans docs/dgfip/.

Page officielle Test Compta Demat : https://www.economie.gouv.fr/dgfip/outil-de-test-des-fichiers-des-ecritures-comptables-fec

Documentation DINUM sur les logiciels libres : https://code.gouv.fr/documentation/

Ces pages ont été consultées le 1er janvier 2027. Leur mention ne vaut pas soutien au projet.

**Contact : BSSAS — bernard.simeon.mt@gmail.com**

---

## 4. Accès public et téléchargements

Le dépôt et les archives sont accessibles sans compte GitHub. Aucun compilateur Rust n’est nécessaire pour utiliser les exécutables.

[Dépôt public : github.com/ImMithik/fec-libre](https://github.com/ImMithik/fec-libre)

[Page de la release 0.4.1 et instructions d’installation](https://github.com/ImMithik/fec-libre/releases/tag/v0.4.1)

### Télécharger l’application

[Mac - Intel et Apple Silicon - archive ZIP](https://github.com/ImMithik/fec-libre/releases/download/v0.4.1/FEC-Libre-0.4.1-mac-universel.zip)

macOS 11 ou ultérieur. Décompresser, déplacer FEC Libre.app dans Applications, puis ouvrir.

[Windows - Intel/AMD 64 bits - archive ZIP](https://github.com/ImMithik/fec-libre/releases/download/v0.4.1/FEC-Libre-0.4.1-windows-x86_64.zip)

Windows 10/11 x64. Décompresser toute l’archive, puis ouvrir FEC-Libre.exe.

[Linux - Intel/AMD 64 bits - archive tar.gz](https://github.com/ImMithik/fec-libre/releases/download/v0.4.1/FEC-Libre-0.4.1-linux-x86_64.tar.gz)

Linux avec glibc 2.36 ou ultérieure, X11/Wayland, OpenGL et un portail de sélection de fichiers. Extraire puis lancer ./FEC-Libre. Les dépendances sont précisées dans LISEZ-MOI.txt.

### Sources et intégrité

[Sources complètes de la version 0.4.1](https://github.com/ImMithik/fec-libre/releases/download/v0.4.1/FEC-Libre-0.4.1-sources.zip)

[Empreintes SHA-256 des quatre archives](https://github.com/ImMithik/fec-libre/releases/download/v0.4.1/FEC-Libre-0.4.1-SHA256SUMS.txt)

Les licences et notices sont incluses. Les liens de téléchargement publics et les empreintes des fichiers publiés ont été vérifiés.

### Statut de distribution

Application Windows non signée ; application Mac signée ad hoc, non notarisée par Apple. Des avertissements de sécurité peuvent apparaître. La signature éditeur et la notarisation restent à mettre en place. Les essais automatisés ne remplacent pas une recette manuelle complète, notamment sous Windows.

**Contact : BSSAS — bernard.simeon.mt@gmail.com**
