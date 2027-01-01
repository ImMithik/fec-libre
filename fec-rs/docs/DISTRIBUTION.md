# Exécutables Windows et Linux — 0.4.1

Les archives visent les processeurs Intel/AMD 64 bits (x86_64). Elles contiennent l’interface graphique, la commande facultative, les licences de l’application, des dépendances Rust, de la police et des bibliothèques de support du compilateur. Aucune installation de Rust n’est nécessaire chez l’utilisateur.

## Windows

Archive ZIP portable : décompresser, puis ouvrir `FEC-Libre.exe`. La commande est `fec-libre-cli.exe`. Cible Rust : x86_64-pc-windows-gnu. Les bibliothèques de support MinGW sont liées statiquement ; les bibliothèques système Windows restent dynamiques. L’exécutable n’est pas signé. Windows 10/11 x64 est le périmètre prévu ; aucun installateur ou mécanisme de mise à jour automatique n’est fourni.

## Linux

Archive tar.gz : décompresser, puis lancer `./FEC-Libre`. La commande est `./fec-libre-cli`. Cible x86_64-unknown-linux-gnu ; compilation sous Debian 12. Le périmètre annoncé est glibc 2.36 ou ultérieure (Debian 12/13, Ubuntu 24.04 par exemple). Alpine/musl et les processeurs ARM ne sont pas couverts par cette archive.

Le bureau doit fournir X11 ou Wayland, OpenGL et les bibliothèques usuelles X11/Wayland/xkbcommon. Le sélecteur de fichiers rfd utilise xdg-desktop-portal et le backend correspondant au bureau. Les commandes de dépendances figurent dans LISEZ-MOI.txt. Les paquets système ne sont pas incorporés à l’archive.

## Vérifications et limites

- 81 tests Rust réussis sous Linux dans le conteneur Debian 12 x86_64.
- 136 fichiers fictifs comparés sous Linux et 10 cas représentatifs sous Wine : rapports complets et codes de sortie comparés à la version Mac ; empreintes des fichiers vérifiées.
- Interface Linux maintenue en fonctionnement dix secondes sous Xvfb/Mesa, puis arrêtée par le banc. Ce contrôle ne teste pas toutes les interactions ou le sélecteur de fichiers.
- Windows : PE x86_64 inspecté, dépendances système vérifiées et moteur exécuté sous Wine 10. **Pas de validation dans une session Windows native.** L’essai graphique sous Wine/Rosetta est non concluant (erreurs de l’émulateur). Les tests parallèles Wine ont été interrompus après un blocage ; la sélection de dix cas est exécutée en série.

La compilation et les tests utilisent des conteneurs x86_64 sur le Mac ARM. Ils ne remplacent pas des essais sur les machines et bureaux réellement utilisés. Le fichier VALIDATION.txt dans chaque archive distingue ces niveaux de vérification.

## Construction locale reproductible

Les moteurs et les règles ne changent pas pour cette distribution. Les outils de compilation, Docker et Wine sont réservés au développement et ne sont pas nécessaires pour utiliser les exécutables.

Depuis la racine du dépôt, après avoir récupéré les dépendances avec `cargo fetch --manifest-path fec-rs/Cargo.toml --locked` :

```sh
docker build --platform linux/amd64 -t fec-libre-distribution:0.4.1 fec-rs/scripts/distribution
mkdir -p dist/build-windows-linux
docker run --rm --platform linux/amd64 --network none \
  -e RUSTUP_TOOLCHAIN=1.101.0 \
  -v "$PWD:/work:ro" \
  -v "$HOME/.cargo/registry:/usr/local/cargo/registry:ro" \
  -v fec-libre-dist-target-041:/build \
  -v "$PWD/dist/build-windows-linux:/output" \
  fec-libre-distribution:0.4.1 sh /work/fec-rs/scripts/distribution/build.sh
```

Les analyses de comparaison s’exécutent ensuite sans réseau. Le script `prepare_checks.py` calcule les résultats de référence avec la version locale macOS déjà compilée. Le script `check_platforms.py` confronte les rapports complets Linux et Windows/Wine à ces références, en neutralisant uniquement le chemin d’entrée propre au système. Les empreintes des fichiers vérifient qu’ils sont restés intacts.

```sh
python3 fec-rs/scripts/distribution/prepare_checks.py
docker build --platform linux/amd64 -f fec-rs/scripts/distribution/Dockerfile.wine \
  -t fec-libre-wine:0.4.1 fec-rs/scripts/distribution
docker run --rm --platform linux/amd64 --network none \
  -v "$PWD:/work:ro" -v "$PWD/dist/build-windows-linux:/output" \
  fec-libre-wine:0.4.1 dbus-run-session -- xvfb-run -a \
  sh /work/fec-rs/scripts/distribution/smoke.sh
```

Le paquetage se fait avec `python3 fec-rs/scripts/package_desktop.py --build-dir dist/build-windows-linux`, après `python3 fec-rs/scripts/distribution/record_validation.py`, qui exige les preuves de validation et écrit BUILD.json et VALIDATION.txt. Le fichier SHA256SUMS permet de vérifier les deux archives.

Le workflow GitHub existant continue de prévoir les tests sur les trois systèmes et conserve maintenant la commande en plus de l’interface. Aucun workflow distant n’est déclenché par cette préparation locale.
