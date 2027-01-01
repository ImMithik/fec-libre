# Validation de l’interface 0.2.0

- 31 tests passent sur macOS ARM64 : 9 tests d’interface/état/export, 19 du moteur et 3 CLI.
- Formatage et Clippy strict passent avec la fonctionnalité desktop.
- Compilation release ARM64 et Intel macOS ; assemblage universel, signature ad hoc vérifiée.
- `cargo check --features desktop --locked --all-targets` passe pour Windows GNU x86_64 et Linux GNU x86_64. Ce contrôle ne produit pas leurs exécutables et ne remplace pas un essai natif.
- Essai de la vraie fenêtre Mac : ouverture par Cmd+O, sélection native, analyse d’une date impossible, erreur ligne 2/EcritureDate, filtre Alertes vide, recherche « introuvable » sans résultat.
- Le dépôt de fichier est testé par événement egui injecté ; les états vide, analyse, résultats et filtres sont rendus à 720×560 et 1100×760.
- Les tests vérifient l’annulation, les erreurs de lecture, la sélection multiple refusée, les changements de réglage, l’export texte/JSON et le refus d’écraser un fichier ou un lien symbolique.

## Distribution

La palette bleu/blanc/rouge et la police Inter (SIL OFL, jointe) sont intégrées, sans chargement réseau. L’application est indépendante de la DGFiP. XML et PDF ne sont pas implémentés. Le workflow prépare les tests et exécutables des trois systèmes ; aucune exécution distante ni notarisation Apple n’est revendiquée.

Les licences tierces sont recueillies depuis les paquets Cargo ; celles absentes de certains paquets sont complétées depuis leurs dépôts, avec URL de provenance. Les paquets dispatch et r-efi sont fournis avec leurs déclarations de licence et notices du code, faute de fichier de licence séparé dans leur distribution.
