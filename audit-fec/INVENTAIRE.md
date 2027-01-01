# Inventaire des contrôles et plan de tests

Base : `1563a42a260e754a7543b2ee178d4300d1582db5`, version déclarée `1_00_10b`.

Lecture statique du code : les résultats attendus ci-dessous sont déduits des branches lues, pas mesurés en exécutant le logiciel. Ils doivent être confirmés lors des tests comparatifs. Aucun avis de conformité fiscale actuelle n’est donné.

E/O : erreurs ; V : valeur requise absente ; A : alerte ; S/I : informations ; X : diagnostic XML séparé. Le verdict doit être testé indépendamment du compteur interne.

## F01 — Entrée : Actif

Source : [init.pl:403](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/init.pl) (ligne 403 dans la copie figée).

Nom du fichier : extraction du préfixe SIREN et de la clôture 20xx ; expression non ancrée en fin, préfixe pas limité à neuf chiffres.

**Tests à prévoir :** 123456789FEC20241231.txt reconnu ; nom sans FEC rejeté ; préfixe ABC, suffixe supplémentaire et date 20241339 à caractériser.

**Portage :** Remplacer par un parseur explicite ; durcissement séparé de la compatibilité.

## F02 — Entrée : Actif

Source : [init.pl:591](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/init.pl) (ligne 591 dans la copie figée).

Détecte tabulation puis barre verticale à partir de neuf champs ; virgule et point-virgule seulement avant 2013.

**Tests à prévoir :** Tabulation/barre verticale reconnues ; point-virgule refusé en 2013, accepté en 2012 si neuf champs ; mélange des séparateurs à caractériser.

**Portage :** Conserver le choix de période et les diagnostics ; éviter les heuristiques ambiguës.

## F03 — Entrée : Normalisation

Source : [alto2_fonctions.pl:655](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/alto2_fonctions.pl) (ligne 655 dans la copie figée).

Détection CRLF, CR ou LF dans les 4096 premiers octets.

**Tests à prévoir :** Même FEC avec les trois fins de ligne et sans retour final ; ligne de plus de 4096 octets ; fins mixtes.

**Portage :** Lecture en flux avec numéros de ligne stables.

## F04 — Entrée : Normalisation

Source : [trt_entete.pl:84](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/trt_entete.pl) (ligne 84 dans la copie figée).

Retire BOM UTF-8 et octets NUL dans l’en-tête ; nettoyage des espaces et des caractères du nom de colonne.

**Tests à prévoir :** En-tête avec/sans BOM ; accents ; espaces ; NUL ; octets non décodables.

**Portage :** Définir explicitement encodages acceptés et transformations ; ne pas assimiler retrait NUL à prise en charge UTF-16.

## F05 — En-tête : Actif

Source : [trt_entete.pl:116](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/trt_entete.pl) (ligne 116 dans la copie figée).

Association insensible à la casse des noms FEC aux noms internes via fmt_arrete, indépendamment de leur position.

**Tests à prévoir :** Nom canonique, minuscules, colonne déplacée, nom inconnu ; collisions après nettoyage.

**Portage :** Table de champs déclarative ; contrôle strict de l’ordre à traiter comme ajout.

## F06 — En-tête : Normalisation

Source : [trt_entete.pl:97](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/trt_entete.pl) (ligne 97 dans la copie figée).

Un séparateur terminal ajoute la colonne fictive ZFICTIFZ.

**Tests à prévoir :** Séparateur final présent dans toutes les lignes ou seulement dans l’en-tête ; dernier champ vide réel.

**Portage :** Préserver les champs terminaux sans colonne fictive interne.

## F07 — Profils : Actif

Source : [trt_txt.pl:320](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/trt_txt.pl) (ligne 320 dans la copie figée).

Quatre profils BIC, COM, BAT, BNCT ; types et obligations extraits des fichiers SQL.

**Tests à prévoir :** Un fichier de référence par profil ; retrait individuel de chaque colonne ; comparaison des profils.

**Portage :** Remplacer la lecture de SQL par des schémas Rust explicites ; voir champs-profils.csv.

## F08 — En-tête : Erreur O

Source : [trt_txt.pl:394](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/trt_txt.pl) (ligne 394 dans la copie figée).

Colonne SQL NOT NULL sans DEFAULT absente : diagnostic O.

**Tests à prévoir :** Retirer EcritureNum, EcritureDate, CompteNum, CompteLib, EcritureLib, Debit ou Credit : O attendu.

**Portage :** Séparer présence de colonne et valeur obligatoire.

## F09 — En-tête : Verdict

Source : [trt_txt.pl:1206](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/trt_txt.pl) (ligne 1206 dans la copie figée).

Depuis 2013, le bilan de colonnes intervient aussi dans le verdict, même pour des colonnes SQL non NOT NULL.

**Tests à prévoir :** Retirer CompAuxNum vide ; croiser colonne absente, E/O et V pour les huit combinaisons.

**Portage :** Ne pas limiter les colonnes requises aux contraintes NOT NULL ; caractériser le calcul de rang du bilan.

## F10 — En-tête : Information S

Source : [trt_txt.pl:440](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/trt_txt.pl) (ligne 440 dans la copie figée).

Détection des colonnes supplémentaires ; traitement de mapping distinct du contrôle fiscal.

**Tests à prévoir :** Ajouter une colonne texte, numérique et vide ; s’assurer qu’une colonne supplémentaire ne produit pas seule E/O.

**Portage :** Conserver l’information sans imposer une interface de mapping.

## F11 — En-tête : Actif conditionnel

Source : [trt_txt.pl:552](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/trt_txt.pl) (ligne 552 dans la copie figée).

Détection de collisions dans le mapping interactif ; pas une garantie générale de détection de tous les doublons d’en-tête.

**Tests à prévoir :** Doublons exacts, casse différente, noms internes réservés, collisions après normalisation.

**Portage :** Ajouter un diagnostic systématique de doublon et documenter la différence.

## F12 — Structure : Erreur E

Source : [trt_txt.pl:654](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/trt_txt.pl) (ligne 654 dans la copie figée).

Fichier sans ligne de données (au plus une ligne comptée).

**Tests à prévoir :** Zéro octet ; en-tête seul ; en-tête et deux écritures.

**Portage :** Rejeter les fichiers sans données avec un message unique.

## F13 — Structure : Erreur E

Source : [trt_txt.pl:704](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/trt_txt.pl) (ligne 704 dans la copie figée).

Une ligne découpée en un seul champ est qualifiée de vide et ignorée après journalisation.

**Tests à prévoir :** Ligne vide au milieu ; ligne non vide sans séparateur ; vérifier E dans le rapport malgré compteur local non incrémenté.

**Portage :** Distinguer ligne vide et ligne mal formée.

## F14 — Structure : Erreur E

Source : [trt_txt.pl:716](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/trt_txt.pl) (ligne 716 dans la copie figée).

Chaque ligne doit avoir autant de champs que l’en-tête.

**Tests à prévoir :** Une colonne en moins/en plus ; cellule terminale vide ; séparateur dans un libellé.

**Portage :** Comparer les nombres de champs sans perdre les cellules vides.

## F15 — Structure : Normalisation

Source : [trt_txt.pl:670](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/trt_txt.pl) (ligne 670 dans la copie figée).

Remplace espaces insécables, retire NUL et certains espaces autour des séparateurs.

**Tests à prévoir :** Libellé accentué, espace insécable UTF-8/latin, NUL, espaces significatifs internes.

**Portage :** Garder octets originaux et valeur normalisée distincts.

## F16 — Valeurs : Erreur E

Source : [trt_txt.pl:790](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/trt_txt.pl) (ligne 790 dans la copie figée).

Valeur vide d’un champ NOT NULL non numérique.

**Tests à prévoir :** EcritureNum et CompteLib vides ou espaces : E ; CompAuxLib vide : pas de E pour cette seule cause.

**Portage :** Validation par champ et profil.

## F17 — Valeurs : Erreur V

Source : [trt_txt.pl:322](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/trt_txt.pl) (ligne 322 dans la copie figée).

Depuis 2013 : valeurs requises additionnelles BIC/COM (journal, libellés, pièce, validation), BAT/BNCT (pièce et date de pièce). Certains champs sont déjà captés par E.

**Tests à prévoir :** Vider chaque champ ciblé ; clôture 2012/2013 ; vérifier E prioritaire si NOT NULL ; DateRglt et ModeRglt exclus de cette liste.

**Portage :** Conserver distinction E/V pour comparaison puis fournir un diagnostic uniforme côté utilisateur.

## F18 — Comptes : Alerte A

Source : [trt_txt.pl:817](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/trt_txt.pl) (ligne 817 dans la copie figée).

Le numéro de compte doit commencer par trois chiffres ; le suffixe est libre dans le contrôle texte.

**Tests à prévoir :** 401 et 401ABC sans A ; AB1 et 40 avec A ; 401-ABC accepté par ce contrôle texte.

**Portage :** Comparer avec le XSD, plus contraignant ; ne pas confondre alerte et rejet.

## F19 — Montants : Normalisation

Source : [trt_txt.pl:829](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/trt_txt.pl) (ligne 829 dans la copie figée).

Tout champ numérique vide devient zéro, y compris les débits/crédits obligatoires.

**Tests à prévoir :** Débit vide/crédit positif ; les deux vides ; montant devise vide.

**Portage :** Représenter absence et zéro séparément avant décision de compatibilité.

## F20 — Montants : Erreur E

Source : [trt_txt.pl:838](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/trt_txt.pl) (ligne 838 dans la copie figée).

Le point décimal est refusé en fichier plat ; la virgule est convertie pour le calcul.

**Tests à prévoir :** 12,34 sans E numérique ; 12.34 avec E ; 12 entier ; vérifier XML séparément.

**Portage :** Parseur décimal exact, politique selon format d’entrée.

## F21 — Montants : Erreur E

Source : [trt_txt.pl:850](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/trt_txt.pl) (ligne 850 dans la copie figée).

Refus des séparateurs de milliers et de plusieurs ponctuations/espaces détectés.

**Tests à prévoir :** 1 234,56 ; 1.234,56 ; 1,234,56 ; 1234,56.

**Portage :** Tester espaces ordinaires et insécables après normalisation.

## F22 — Montants : Erreur E / tolérances

Source : [trt_txt.pl:864](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/trt_txt.pl) (ligne 864 dans la copie figée).

Expression numérique permissive : signes en tête/queue et notation scientifique ; double moins refusé.

**Tests à prévoir :** -12,34 ; 12,34- ; +12 ; 1E3 ; texte ABC ; signes multiples ++1 ; virgule seule.

**Portage :** Caractériser les acceptations anormales avant durcissement ; pas de flottants pour les montants Rust.

## F23 — Dates : Erreur E / tolérances

Source : [trt_txt.pl:926](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/trt_txt.pl) (ligne 926 dans la copie figée).

Dates vides ou composées de zéros/tirets/barres/points admises si non NOT NULL ; certaines valeurs vides sont par ailleurs signalées V.

**Tests à prévoir :** EcritureDate vide/zéro : E ; DateLet vide/zéro : toléré ; ValidDate vide en BIC 2013 : V.

**Portage :** Ne pas confondre format date et obligation de valeur.

## F24 — Dates : Erreur E / tolérances

Source : [trt_txt.pl:947](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/trt_txt.pl) (ligne 947 dans la copie figée).

Accepte année-mois-jour et jour-mois-année, séparateurs facultatifs/répétés et heure optionnelle.

**Tests à prévoir :** 20241231 ; 31/12/2024 ; 2024-12-31 ; horodatage ; texte invalide.

**Portage :** Prévoir mode de comparaison historique et règle normative séparée.

## F25 — Dates : Erreur E partielle

Source : [trt_txt.pl:955](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/trt_txt.pl) (ligne 955 dans la copie figée).

Contrôle mois supérieur à 12 ou jour supérieur à 31 seulement pour les années 1900–2099 ; pas de calendrier complet dans cette branche.

**Tests à prévoir :** 20241301 rejeté ; 20240230, 20240001, 20240100 acceptations à capturer ; 19000229/20000229.

**Portage :** Ajouter une vraie validation calendaire avec tests bissextiles, comme correction documentée.

## F26 — Dates : Alerte A

Source : [trt_txt.pl:985](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/trt_txt.pl) (ligne 985 dans la copie figée).

Année hors 1900–2099 détectée par une autre branche ; bornes jour/mois non revérifiées dans cette branche.

**Tests à prévoir :** 18991231 et 21000101 : A ; dates hors période avec mois 13 à caractériser.

**Portage :** Éviter des bornes d’année arbitraires dans le moteur normatif sans justification.

## F27 — Débit/crédit : Alerte A

Source : [trt_txt.pl:1014](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/trt_txt.pl) (ligne 1014 dans la copie figée).

Chaque ligne doit avoir exactement un côté non nul ; les deux nuls ou les deux non nuls produisent A.

**Tests à prévoir :** 100/0 et 0/100 sans A ; 0/0 et 100/20 avec A ; montants négatifs.

**Portage :** Conserver gravité historique distincte des erreurs structurelles.

## F28 — Débit/crédit : Actif

Source : [trt_entete.pl:145](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/trt_entete.pl) (ligne 145 dans la copie figée).

Montant/Sens convertis en Debit/Credit : D ou +1 au débit, C ou -1 au crédit ; sens inconnu retourne une erreur.

**Tests à prévoir :** D,d,C,c,+1,-1 avec espaces ; sens X ou vide ; un seul des deux champs ; colonne en position zéro.

**Portage :** Conversion en mémoire, sans modifier le fichier ; traiter le défaut des indices strictement positifs.

## F29 — Totaux : Information / contrôle désactivé

Source : [trt_txt.pl:1037](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/trt_txt.pl) (ligne 1037 dans la copie figée).

Calcule et affiche les cumuls arrondis ; alerte déséquilibre global commentée.

**Tests à prévoir :** Totaux égaux puis différents : pas d’alerte dédiée au déséquilibre ; 0,1+0,2, montants négatifs, grands nombres.

**Portage :** Calcul décimal exact ; équilibre global éventuel comme contrôle supplémentaire, non comme reproduction.

## F30 — XML : Actif

Source : [init.pl:447](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/init.pl) (ligne 447 dans la copie figée).

Détection XML par déclaration sur la première ligne ; recherche du schéma dans les 300 premiers octets.

**Tests à prévoir :** Déclaration avec/sans BOM ; espaces initiaux ; attribut schéma après 300 octets ; absent/inconnu.

**Portage :** Parser la structure XML sans limite arbitraire de 300 octets.

## F31 — XML : Erreur bloquante

Source : [init.pl:495](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/init.pl) (ligne 495 dans la copie figée).

Validation par xmllint et quatre schémas XSD embarqués avant conversion.

**Tests à prévoir :** Chaque schéma valide ; balise manquante, dupliquée ou déplacée ; XML mal formé ; schéma absent.

**Portage :** Préserver une vraie validation XSD ou prouver l’équivalence d’une implémentation Rust.

## F32 — XML : Contraintes XSD

Source : [formats_xsd.tar:1](xsd-contraintes.json) (ligne 1 dans la copie figée).

Hiérarchie comptabilite/exercice/journal/ecriture/ligne ; exactement un exercice, au moins un journal, au moins deux lignes par écriture ; ordre imposé par sequence.

**Tests à prévoir :** Zéro/deux exercices ; zéro journal ; journal sans écriture ; écriture avec une seule/deux lignes ; ordre inversé.

**Portage :** Tester chaque cardinalité extraite dans xsd-contraintes.json ; le journal vide passe le XSD mais pas nécessairement le traitement aval.

## F33 — XML : Contraintes XSD

Source : [formats_xsd.tar:1](xsd-contraintes.json) (ligne 1 dans la copie figée).

Colonnes et cardinalités diffèrent entre VII-1, VIII-3, VIII-5, VIII-7 ; types date/dateTime, compte et sens.

**Tests à prévoir :** Retirer chaque élément ; dates impossibles ; CompteNum 401-ABC ; les six sens autorisés et un sens interdit.

**Portage :** Ne pas déduire le XML des seules règles du fichier plat.

## F34 — XML : Contraintes XSD

Source : [formats_xsd.tar:1](xsd-contraintes.json) (ligne 1 dans la copie figée).

Choix Debit OU Credit OU paire Montant/Sens ; alias CompAux/CompteAux ; extensions xs:any lax ; montants xs:float.

**Tests à prévoir :** Les trois branches du choix ; Debit+Credit ; deux alias simultanés ; extension ; INF/NaN/scientifique à tester au XSD et en aval.

**Portage :** Les contraintes de groupe sont conservées dans l’extraction JSON.

## F35 — XML : Conversion

Source : [trt_xml.pl:257](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/trt_xml.pl) (ligne 257 dans la copie figée).

Mapping journal/écriture/ligne vers 18, 21 ou 22 colonnes ; informations héritées et remise à zéro des données de ligne.

**Tests à prévoir :** Deux journaux, deux écritures, plusieurs lignes ; données optionnelles présentes puis absentes ; BAT/BNCT.

**Portage :** Tester absence de fuite de valeurs entre lignes et propagation correcte des champs parents.

## F36 — XML : Conversion

Source : [trt_xml.pl:441](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/trt_xml.pl) (ligne 441 dans la copie figée).

Conversion Montant/Sens et adaptation point/virgule avant contrôle texte.

**Tests à prévoir :** Deux lignes XML 12.34 en D puis C, variantes +1/-1 ; comparer au fichier plat 12,34.

**Portage :** Régression dédiée à la correction XML de 2021.

## F37 — XML : Diagnostics X

Source : [trt_xml.pl:634](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/trt_xml.pl) (ligne 634 dans la copie figée).

Contrôles DS, NU, NC additionnels ; X n’est pas compté dans E/O/V du verdict principal.

**Tests à prévoir :** ModeRglt non date (mapping DS suspect), compte avec suffixe, nombre scientifique valide XSD ; mesurer X et verdict séparément.

**Portage :** Ne pas convertir automatiquement tout X en erreur bloquante sans décision.

## F38 — XML : Conversion / extensions

Source : [trt_xml.pl:553](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/trt_xml.pl) (ligne 553 dans la copie figée).

Collecte des champs supplémentaires ; mapping ne liste que CompteAuxNum/Lib alors que XSD accepte aussi CompAuxNum/Lib.

**Tests à prévoir :** Deux alias permis séparément ; extensions vides et répétées ; texte livré en fragments au parseur.

**Portage :** Vérifier perte/reclassement possible des alias et bonne concaténation des fragments.

## F39 — Rapport : Verdict

Source : [trt_txt.pl:1206](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/trt_txt.pl) (ligne 1206 dans la copie figée).

Avant 2013 : E/O ; depuis 2013 : E/O, V et complétude du bilan ; A seul ne suffit pas à rejeter.

**Tests à prévoir :** Table de vérité de huit combinaisons ; A seul ; X seul ; périodes 2012/2013.

**Portage :** Verdict calculé dans le moteur, indépendant du PDF et des journaux.

## F40 — Rapport : Agrégation

Source : [alto2_fonctions.pl:268](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/alto2_fonctions.pl) (ligne 268 dans la copie figée).

Regroupement des diagnostics et limitation autour de 50 000 répétitions par type.

**Tests à prévoir :** Erreur unique puis répétée ; 49 999/50 000/50 001 occurrences ; valeurs contenant deux-points et apostrophes.

**Portage :** Compteurs exacts, exemples bornés, codes stables et numéros de ligne structurés.

## F41 — Rapport : Information

Source : [trt_txt.pl:1341](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/trt_txt.pl) (ligne 1341 dans la copie figée).

Rapport précisant la portée structurelle et l’absence d’attestation administrative.

**Tests à prévoir :** Version, profil, fichier, synthèse et avertissement présents ; accents et longs libellés.

**Portage :** Produire un résultat structuré puis JSON/texte/PDF sans attribuer notre version à la DGFiP.

## F42 — Hors moteur : Interface historique

Source : [init.pl:298](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/init.pl) (ligne 298 dans la copie figée).

Identifiant Alpage requis et normalisé ; anciens imports liés au mode alimentation ; choix de plan comptable transmis.

**Tests à prévoir :** Alpage vide/invalide ; vérifier que le moteur autonome n’en dépend pas ; tester profils réellement utilisés.

**Portage :** Ne pas porter Alpage/LDAP/PostgreSQL comme contraintes FEC ; inventaire du code alimentation hors périmètre.

## F43 — Ajout proposé : Non démontré / désactivé

Source : [trt_txt.pl:716](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/trt_txt.pl) (ligne 716 dans la copie figée).

Pas de contrôle général actif repéré pour ordre normatif des colonnes, chronologie, séquence continue ou doublons d’écritures ; contrôle mélange tabulation/barre commenté.

**Tests à prévoir :** Créer cas colonnes permutées, dates décroissantes, séquence trouée, lignes identiques et séparateurs mixtes.

**Portage :** Ne pas présenter ces contrôles comme repris de l’ancien outil ; définir leurs règles et exceptions séparément.

## F44 — Ajout proposé : Fiabilité

Source : [init.pl:327](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/init.pl) (ligne 327 dans la copie figée).

Copie historique peut être réutilisée sur seule égalité de taille au-delà de 1 Mo ; adaptations en place dans le répertoire de travail.

**Tests à prévoir :** Deux fichiers différents de même nom et taille ; source en lecture seule ; deux analyses simultanées ; chemins accentués.

**Portage :** Lecture seule de l’entrée, espace de travail isolé et résultat rattaché au bon contenu.

## F45 — Ajout proposé : Robustesse XML

Source : [init.pl:540](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/init.pl) (ligne 540 dans la copie figée).

Résolution de schémas et parsing à isoler dans la future version locale.

**Tests à prévoir :** Schéma distant, DTD/entité externe, XML profond et trop gros : arrêt maîtrisé sans accès réseau ni lecture de fichiers externes.

**Portage :** Schémas locaux autorisés seulement ; budgets de ressources et erreurs explicites.

## F46 — Ajout proposé : Multiplateforme

Source : [trt_txt.pl:552](https://github.com/vcabaret/Test-Compta-Demat/blob/1563a42a260e754a7543b2ee178d4300d1582db5/src/testeur/trt_txt.pl) (ligne 552 dans la copie figée).

Objectif Rust commun aux trois systèmes, sans dépendance d’exécution au shell ou à Tk.

**Tests à prévoir :** Même corpus sous macOS ARM/Intel, Windows et Linux ; chemins Unicode ; gros fichier ; annulation ; disque plein.

**Portage :** Moteur sans interface, lecture en flux, diagnostics identiques entre systèmes.
