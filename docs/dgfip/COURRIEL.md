# Courriel prêt à copier - dossier et téléchargements publics

**Destinataire :** équipe responsable de Test Compta Demat, à identifier.

**Objet :** Proposition de contribution libre - vérificateur FEC multiplateforme en Rust

Bonjour,

Je porte, sous le nom BSSAS, le projet FEC Libre : une application indépendante en Rust permettant de vérifier localement des FEC texte et XML, avec une interface prévue pour macOS, Windows et Linux.

Ce travail s’appuie sur l’étude des sources historiques de Test Compta Demat et conserve les schémas XML d’origine. Les sources sont proposées sous licence CeCILL 2.1, avec les attributions, les tests et les différences de comportement documentées.

Sur un corpus de 96 XML fictifs, 94 verdicts concordent avec les scripts historiques ; deux différences proviennent du contrôle supplémentaire d’équilibre par écriture. L’interface Windows reste à valider sur une machine Windows native. Le projet est présenté pour évaluation et ne revendique aucune validation officielle ni attestation de conformité fiscale.

Vous trouverez en pièce jointe le dossier de présentation, avec le fonctionnement, les résultats et les limites. Le code source et les exécutables sont désormais disponibles publiquement :

- [Dépôt public et documentation](https://github.com/ImMithik/fec-libre)
- [Release 0.4.1 et instructions d’installation](https://github.com/ImMithik/fec-libre/releases/tag/v0.4.1)
- [Téléchargement Mac - Intel et Apple Silicon](https://github.com/ImMithik/fec-libre/releases/download/v0.4.1/FEC-Libre-0.4.1-mac-universel.zip)
- [Téléchargement Windows - Intel/AMD 64 bits](https://github.com/ImMithik/fec-libre/releases/download/v0.4.1/FEC-Libre-0.4.1-windows-x86_64.zip)
- [Téléchargement Linux - Intel/AMD 64 bits](https://github.com/ImMithik/fec-libre/releases/download/v0.4.1/FEC-Libre-0.4.1-linux-x86_64.tar.gz)

Les tests automatisés et les compilations ont réussi sur les trois systèmes dans [GitHub Actions](https://github.com/ImMithik/fec-libre/actions/runs/53118069611). Les essais manuels de l’interface restent à compléter. L’exécutable Windows est non signé et l’application Mac n’est pas notarisée par Apple ; des avertissements de sécurité peuvent apparaître à l’ouverture.

La release fournit aussi les sources correspondantes, les notices de licence et les empreintes SHA-256.

Pourriez-vous m’orienter vers l’équipe compétente afin de proposer une courte démonstration et d’étudier l’intérêt d’une contribution ou d’une expérimentation ?

Cordialement,

BSSAS
bernard.simeon.mt@gmail.com

---

## Envoi

Joindre `FEC-Libre-presentation-DGFiP.pdf` ; préférer un lien vers les sources et les téléchargements plutôt que des exécutables en pièce jointe. Ne joindre aucun FEC réel.

La [page officielle de l’outil](https://www.economie.gouv.fr/dgfip/outil-de-test-des-fichiers-des-ecritures-comptables-fec) indique le **0809 400 210** comme assistance. Ce contact peut servir à demander une orientation ; ce n’est pas un guichet identifié de réception de contributions. Information consultée le 1er janvier 2027.

Aucun message n’a été envoyé dans le cadre de cette préparation.
