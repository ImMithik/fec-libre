# FEC Libre

[Dépôt GitHub](https://github.com/ImMithik/fec-libre)

**Vérifier un fichier des écritures comptables sur Mac, Windows et Linux, en local.**

FEC Libre est un projet indépendant porté par **BSSAS**, écrit en Rust avec une interface native egui/eframe. Déposez un FEC texte ou XML, consultez les erreurs par ligne et exportez un rapport texte ou JSON. Le fichier d’origine n’est pas modifié ; aucune donnée comptable n’est envoyée à un serveur.

Version **0.4.1**, proposée pour évaluation. Ce projet n’est ni officiel, ni agréé, ni validé par la DGFiP. L’absence d’erreur détectée ne constitue pas une attestation de conformité fiscale.

## Essayer

Les exécutables doivent être distribués dans les releases du dépôt avec leurs licences et les sources correspondantes. Les archives locales de préparation ne sont pas incluses dans Git. Si aucune release n’est encore publiée, compiler depuis les sources :

```sh
cd fec-rs
cargo run --locked --features desktop --bin fec-libre-gui
```

Rust est fixé par `rust-toolchain.toml`. Sous Linux, prévoir les bibliothèques de développement X11/Wayland, xkbcommon et OpenGL ; au lancement, un bureau graphique et xdg-desktop-portal avec son backend. Voir le [mode d’emploi](fec-rs/README.md) et la [distribution](fec-rs/docs/DISTRIBUTION.md).

## Ce qui est couvert

- FEC texte : tabulations ou barres verticales, encodages usuels ; XML : quatre schémas historiques embarqués.
- Profils BIC, COM, BAT et BNCT, exercices depuis 2013.
- Structure, champs obligatoires, dates, montants, équilibre par écriture, chronologie et lettrage.
- Diagnostics par ligne, filtres, recherche et exports texte/JSON.

Le [catalogue des règles](fec-rs/docs/REGLES.md) et la [synthèse de validation](docs/validation/README.md) précisent les différences et limites. L’export PDF dans l’application et les exercices antérieurs à 2013 ne sont pas couverts.

| Plateforme | État vérifié pour 0.4.1 |
|---|---|
| macOS Intel / Apple Silicon | Application universelle construite ; interface essayée sur le Mac de développement, pas sur chaque architecture |
| Windows x86_64 | Exécutables construits ; 10 cas CLI sous Wine ; interface non validée sur Windows natif |
| Linux x86_64 | 81 tests et 136 comparaisons en conteneur Debian 12 ; démarrage graphique sous Xvfb, interactions à valider sur bureau réel |

Les paquets sont non signés pour Windows, et signés ad hoc sans notarisation pour macOS. Les résultats des tests et compilations sur les trois systèmes sont consultables dans [GitHub Actions](https://github.com/ImMithik/fec-libre/actions/workflows/rust.yml). Ces tests automatisés ne remplacent pas une recette manuelle de l’interface.

## Vérifier et contribuer

```sh
cd fec-rs
cargo fmt --check
cargo clippy --locked --features desktop --all-targets -- -D warnings
cargo test --locked --features desktop
```

[Contribuer](CONTRIBUTING.md) · [Sécurité](SECURITY.md) · [Historique](CHANGELOG.md) · [Préparer une publication](docs/PUBLICATION.md).

## Proposition à la DGFiP

[Dossier de présentation](docs/dgfip/PRESENTATION.md) · [Version PDF](docs/dgfip/FEC-Libre-presentation-DGFiP.pdf) · [Courriel proposé](docs/dgfip/COURRIEL.md) · [Démonstration](docs/dgfip/DEMONSTRATION.md).

Contact : **BSSAS** — [bernard.simeon.mt@gmail.com](mailto:bernard.simeon.mt@gmail.com).

## Licence et origine

[CeCILL 2.1](LICENSE.fr.txt). Les notices DGFiP, les quatre XSD et les licences des dépendances sont conservés. Voir [NOTICE](NOTICE), [la provenance](audit-fec/provenance.json) et [l’inventaire historique](audit-fec/INVENTAIRE.md).

Le clone historique et sa sauvegarde complète sont conservés localement, hors de ce dépôt public. Pour récupérer la révision analysée : `python3 scripts/fetch_reference.py`. Le moteur Rust et ses tests ordinaires n’ont pas besoin de ce clone.
