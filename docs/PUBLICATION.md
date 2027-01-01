# Publication de FEC Libre

Projet : FEC Libre. Nom de dépôt proposé : `fec-libre`. Responsable public : BSSAS, bernard.simeon.mt@gmail.com. Version applicative : 0.4.1.

## Contenu préparé

Code, fixtures fictives, tests, scripts, licences, notice DGFiP, inventaire et provenance historique, dossier PDF et Markdown, courriel et preuves synthétiques. Le clone historique, son bundle, les compilations, les exécutables et les journaux bruts restent hors Git. `scripts/package_publication.py` construit une archive de sources contrôlée dans `dist/publication/`.

## Avant une release d’exécutables

- Faire passer le workflow GitHub sur les trois systèmes et consulter les résultats. Un build réussi ne valide pas toutes les interactions graphiques.
- Publier les sources correspondant exactement au moteur de la release, avec Cargo.lock, NOTICE et licences des dépendances. Les notices et sources doivent aussi accompagner les archives téléchargées.
- Régénérer les archives après une modification de NOTICE ou du paquetage ; ne pas présenter d’anciennes archives comme contenant les nouvelles notices.
- Fournir les SHA-256 des fichiers réellement publiés et indiquer les architectures, bibliothèques nécessaires et limites de validation.
- Garder le statut de version d’évaluation : interface Windows native non validée ; Linux testé sous Xvfb ; pas de signature Windows ni de notarisation Apple.

## Dépôt GitHub

Dépôt créé en privé : https://github.com/ImMithik/fec-libre. Ce statut permet de vérifier la première CI et de relire le contenu. La décision de le rendre public et de publier une release est distincte de cette préparation.

Configurer les coordonnées du commit selon l’identité publique choisie. Ne pas copier la sauvegarde du dépôt historique ou les répertoires `dist/` et `target/`. Le script de préparation vérifie les chemins personnels, certains formats de secrets et les liens Markdown locaux ; ce contrôle ciblé ne remplace pas un audit de sécurité.

L’URL est renseignée dans le courriel et dans le README. Pour transmettre le dossier à la DGFiP, le dépôt devra être public ou l’accès explicitement accordé au destinataire. Aucun courriel ne doit être envoyé automatiquement.
