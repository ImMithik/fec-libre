# Contribuer à FEC Libre

Présenter le problème et un exemple **entièrement fictif** dans une issue. Ne jamais déposer un FEC réel, même partiellement masqué : comptes, libellés, dates et montants peuvent identifier une entreprise.

Installer Rust via rustup puis utiliser les commandes du README. Les tests ordinaires sont autonomes ; Docker et le clone historique ne sont nécessaires qu’aux comparaisons avec l’ancien moteur. Les dépendances sont verrouillées dans Cargo.lock.

Pour modifier une règle : préciser le profil, le format, la gravité attendue, l’origine de la règle et toute différence avec le moteur historique. Ajouter des cas valides et invalides, puis lancer fmt, clippy et les tests. Ne pas modifier les quatre XSD hérités sans expliquer et versionner explicitement ce changement.

Pour modifier l’interface : essayer une petite fenêtre, les filtres, le sélecteur, le glisser-déposer, l’annulation et les exports. Indiquer l’OS et ce qui a réellement été testé.

Les contributions au projet sont proposées sous CeCILL 2.1. Conserver les attributions existantes ; documenter les dépendances nouvelles et leurs licences. Aucun engagement de délai de maintenance n’est garanti.
