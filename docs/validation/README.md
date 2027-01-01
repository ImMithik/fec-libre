# Synthèse de validation - FEC Libre 0.4.1

Cette synthèse réunit des essais locaux ciblés. Elle ne vaut ni homologation, ni certification, ni preuve d’équivalence universelle.

| Ensemble | Résultat et périmètre |
|---|---|
| Tests Rust | 81 réussis sur macOS et dans Debian 12 x86_64 conteneurisé |
| XSD | 120 comparaisons Uppsala / xmllint réussies |
| Scripts historiques | 96 XML fictifs, 94 verdicts identiques ; deux écarts attendus sur l’équilibre BIC et COM |
| Distribution Linux | 136 rapports et codes de sortie identiques à macOS ; chemins neutralisés |
| Distribution Windows | 10 cas de commande sous Wine ; pas d’interface Windows native validée |
| Interface macOS | Parcours essayé sur le Mac de développement |
| Interface Linux | Processus démarré 10 secondes sous Xvfb/Mesa ; interactions non validées sur bureau réel |

Voir [les 96 résultats](comparaison-xml.json), [leur lecture détaillée](comparaison-xml.md), [la méthode historique](../../fec-rs/docs/VALIDATION-CONTENU-XML.md) et [la distribution](../../fec-rs/docs/DISTRIBUTION.md).

Les anciens fichiers VALIDATION*.md décrivent les étapes successives du développement ; ils ne remplacent pas ce bilan consolidé. Les traces brutes restent locales car certains rapports incluent les chemins du poste. Les fichiers d’essai sont entièrement fictifs.

## Reproduire

Depuis `fec-rs/`, exécuter les commandes fmt, clippy et test du README. Pour le contrôle XSD, installer xmllint puis lancer `cargo build --locked` et `python3 scripts/check_xml_xsd.py`.

Pour la comparaison historique, depuis la racine :

```sh
python3 scripts/fetch_reference.py
cargo build --locked --manifest-path fec-rs/Cargo.toml
docker build -t fec-libre-reference:local fec-rs/scripts/reference
python3 fec-rs/scripts/compare_reference.py
```

Les résultats bruts sont générés sous `audit-fec/comparaison-xml-0.4.1/`, exclu de Git. La préparation réseau des dépendances et images est distincte de l’analyse des fichiers.
