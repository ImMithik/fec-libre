# Vérifications de préparation - 1er janvier 2027

- 81 tests Rust réussis sur le poste macOS, puis 81 tests réussis depuis une extraction de l’archive publiable. Le répertoire de compilation est partagé pour réutiliser le cache ; sources et fixtures proviennent de l’extraction.
- `cargo fmt --check` et `cargo clippy --locked --features desktop --all-targets -- -D warnings` réussis.
- 120 comparaisons XSD avec xmllint réussies.
- Révision et arbre de la référence historique vérifiés par `scripts/fetch_reference.py` sans modification du clone existant.
- Archive vérifiée : liens Markdown locaux, chemins personnels, certains motifs de secrets, absence des répertoires exclus, CRC et SHA-256 de chaque fichier. Ce scan ciblé n’est pas un audit de sécurité.
- PDF de quatre pages rendu et inspecté visuellement, texte et coordonnées vérifiés.

Les règles Rust n’ont pas changé pendant la préparation. Les essais Windows/Wine et Linux décrits dans DISTRIBUTION.md sont des résultats antérieurs ; ils n’ont pas été réexécutés pour la seule mise à jour documentaire. Les archives exécutables locales existantes contiennent leur ancienne notice et doivent être régénérées avant une nouvelle diffusion. Aucune release d’exécutables n’est publiée par cette préparation.

Le dépôt GitHub est créé en privé. Le résultat des workflows distants doit être consulté séparément ; les vérifications locales ci-dessus ne le présument pas.

## Premier passage GitHub

Le premier passage a réussi sur macOS et Linux. Windows a révélé une conversion automatique LF vers CRLF lors du checkout Git : le test construisant explicitement des fins de ligne CRLF produisait alors CR-CR-LF. `.gitattributes` préserve désormais les octets des fixtures et du corpus sur tous les systèmes. Aucun changement du moteur ou assouplissement des assertions n’a été nécessaire. Un nouveau passage complet est requis avant de rendre le dépôt public.
