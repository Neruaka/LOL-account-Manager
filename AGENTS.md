# League Desk · Instructions pour les agents

Ces consignes couvrent tout le dépôt [Neruaka/LOL-account-Manager](https://github.com/Neruaka/LOL-account-Manager). Réponds en français au propriétaire. Garde l’application et ses guides en français et en anglais. Le français est la langue initiale de l’interface.

## Reprendre sur un autre PC

Ouvre la racine du dépôt dans Codex. Utilise ce fichier pour reprendre le contexte technique sans dépendre de l’historique d’un autre ordinateur. Pour une première copie, exécute `git clone https://github.com/Neruaka/LOL-account-Manager.git` puis `Set-Location LOL-account-Manager`.

1. Relis la demande actuelle, [le README](README.md), [le guide utilisateur](native/README.fr.md), [le guide technique](native/README.md) et les [notes de version](docs/releases/). Pour un changement ciblé, consulte les modules concernés et leurs tests.
2. Vérifie le travail en cours avec `git status -sb`, `git branch -vv` et `git log -3 --oneline`. Si le réseau est disponible, lance `git fetch origin --tags` et compare avec `origin/main`. Préserve les modifications locales. Sur un `main` propre, utilise `git merge --ff-only origin/main` pour le mettre à jour si nécessaire.
3. Vérifie la version dans [native/Cargo.toml](native/Cargo.toml) et les [releases GitHub](https://github.com/Neruaka/LOL-account-Manager/releases). Le code, les tests et les notes de la version courante font foi si le bilan ci-dessous a vieilli.
4. Si la demande est simplement de reprendre sur le PC fixe, vérifie l’environnement, compile, teste avec des données fictives et résume les résultats et les points ouverts. Les idées de versions futures ne constituent pas une demande de développement ou de publication.

## Cible et repères

League Desk est un gestionnaire Windows x64 de profils League of Legends personnels. Le développement actif se fait dans **[native/](native/)** en Rust, Iced et SQLite. Les répertoires racine `src/`, `src-tauri/` et `release/` concernent l’ancienne application React/Tauri. Consulte [la migration](docs/legacy.md) pour intervenir sur cet ancien format.

| Version publiée | Fonctionnalités à préserver |
| --- | --- |
| [0.6.1](docs/releases/v0.6.1.md) et [0.6.2](docs/releases/v0.6.2.md) | Cartes personnalisées, emblèmes, sélecteur et suivi des équipes avec démos hors ligne. |
| [0.7.0](docs/releases/v0.7.0.md) | Classement des comptes, rang moyen, taux global et recherche par champion. |
| [0.7.1](docs/releases/v0.7.1.md) | File de synchronisation, reprise après limitation Riot, tri, synchronisation facultative au démarrage et vérification manuelle des releases. |
| [0.7.2](docs/releases/v0.7.2.md) | Top 10, KDA, maîtrise, filtres de saison, période et mode, chargement des parties antérieures. |
| [0.8.0](docs/releases/v0.8.0.md) | Progression sur 7, 30 et 90 jours, objectifs, calendrier, comparatif, sélecteur clavier et scout compact. |

**Référence de reprise** — [v0.8.5](docs/releases/v0.8.5.md). La série 0.8.1 à 0.8.5 a été intégrée par étapes. Contrôler les publications sur GitHub. Les essais locaux utilisent 18 profils fictifs et 2 160 résultats dans un coffre isolé. Le suivi d’une partie réelle reste à vérifier.

**0.8.1 · Fiabilité** — Voir le [bilan local](docs/plan-v0.8.1.md) et la [feuille de route](docs/feuille-de-route.md). La 0.9.x reste à confirmer. Le bilan et les attentes après partie restent en mémoire. Utiliser **Paramètres → Vérifier le formulaire** pour le diagnostic sans saisie. Avec Riot Client Electron installé, le test facultatif `cargo test --locked --release installed_electron_client_is_recognized -- --ignored` vérifie uniquement le fichier signé. Le propriétaire a confirmé la saisie des deux champs. Le clic sur Jouer reste manuel. Le suivi réel reste à vérifier.

**0.8.2 · Sélecteur par champion** — Dans `picker.rs` et `stats.rs`, garder les faibles volumes visibles après le classement et appliquer les raccourcis à l’ordre affiché.

**0.8.3 · Synchronisation à la carte** — La sélection inclut les comptes cochés hors filtre. Dans `sync.rs`, la pause manuelle bloque uniquement les nouveaux départs et reste indépendante des limites Riot et de la validation de clé.

**0.8.4 · Bilan de session et calendrier interactif** — Le calendrier et le bilan utilisent les dates locales. Voir `progress.rs` pour les règles de calcul et `session_ui.rs` pour le détail par profil.

**0.8.5 · Mode streamer** — Le réglage `Data.streamer` est enregistré dans le coffre, désactivé par défaut pour les anciens coffres. Réutiliser les méthodes de `privacy.rs` pour tout nouvel affichage. Les alias ne remplacent jamais les identités stockées.

## Carte du code dans `native/src/`

| Fichiers | Responsabilité |
| --- | --- |
| `main.rs`, `model.rs`, `store.rs` | État, messages, fenêtres, persistance chiffrée et import historique. |
| `ui.rs`, `lang.rs`, `art.rs` | Vues, libellés, portraits, sorts, emblèmes, cache et affichage hors ligne. |
| `bin/play-league.rs`, `picker.rs`, `launcher.rs`, `session.rs`, `shortcut.rs`, `tray.rs` | Lancement, sélection, raccourcis clavier, changement de profil et zone de notification. |
| `autofill.rs`, `trusted_client.rs`, `clip.rs` | Saisie facultative, contrôle du client cible et presse-papiers. |
| `sync.rs`, `postgame.rs`, `keys.rs`, `riot.rs` | File, bilan et attentes après partie, validation de la clé, appels réseau, historique et vérification des versions. |
| `stats.rs`, `champion_ui.rs`, `progress.rs`, `dashboard.rs` | Agrégats, filtres, maîtrise, objectifs et évolution des PL. |
| `scout.rs`, `scout_ui.rs`, `recent.rs` | Équipes, mode compact et résultats publics à la demande. |

## Workflow multi-agent

Pour les développements conséquents, utilise plusieurs agents si disponibles. Pour une correction locale simple, adapte l’effort au changement.

1. **Agent principal** — Définis le périmètre, les critères de réussite, la branche et les fichiers attribués. Fixe d’abord les types, messages, signatures et règles de migration partagés. Conserve la responsabilité de l’intégration et des actions GitHub.
2. **Agent données** — Traite le modèle, le coffre, les statistiques ou l’API selon le besoin. Ajoute des tests de migration, de déduplication et d’erreur réseau sur données simulées.
3. **Agent interface** — Travaille sur les vues concernées, les textes FR/EN, le clavier et les états vide, chargement, erreur et hors ligne. Prépare les scénarios de capture.
4. **Agent de validation** — Relis les changements, recherche les régressions et teste les cas limites. Vérifie les guides et la confidentialité des exemples. Indique les fichiers et scénarios qui justifient chaque constat.
5. **Intégration** — Un seul agent modifie un fichier donné à la fois, surtout `main.rs`, `model.rs` et `ui.rs`. Partage les changements de contrat avant d’intégrer. Évite les compilations simultanées dans le même répertoire Cargo. Chaque agent rend les fichiers touchés, tests effectués et limites restantes.
6. **Reprise après interruption** — Inspecte les diffs, les tâches encore actives et les références distantes avant de rejouer une action. Intègre le travail déjà présent. Si un agent est indisponible, poursuis ses tâches en série. Vérifie le résultat assemblé avant de déclarer une version terminée.

## Compiler et tester sous Windows

Sur le PC fixe, prévois Git, Rust stable x64 via rustup, Visual Studio Build Tools avec la charge C++ pour bureau et le SDK Windows. GitHub Actions utilise MSVC. Exécute les commandes Cargo depuis `native/` pour lire [la configuration locale](native/.cargo/config.toml).

```powershell
# Depuis la racine du dépôt
git --version
rustc -Vv
cargo -V
Set-Location native
cargo fmt --check
cargo test --locked --release
cargo build --locked --release --bins
```

- Avec une session Explorer interactive, exécute aussi `cargo test --locked --release tray::tests -- --ignored`. Indique séparément les tests non exécutés.
- Les binaires par défaut sont `native/target/release/league-desk.exe` et `play-league.exe`. Le second ouvre le sélecteur. Dans le ZIP, il porte le nom `Play League.exe`. Garde les deux ensemble.
- Pour les essais hors ligne, utilise **En direct → Démo** en 5v5, ARAM, Arène et Swarm. Vérifie les vues modifiées en FR/EN, à 1120 × 740 et 930 × 550, le sélecteur au clavier et le scout redimensionné.
- Pour les migrations, utilise un coffre isolé et des données fictives. Vérifie la réouverture, les doublons, les profils non classés et les résultats antérieurs aux 100 fiches détaillées. Reproduis les réponses 401, 403, 429 et les pannes réseau sans clé réelle.
- Les [captures publiées](native/images/) sont versionnées. Les captures des versions 0.8.1 à 0.8.5 ont été obtenues hors dépôt avec des profils fictifs et le moteur Tiny Skia. Le générateur de rendu utilisé pour la 0.8.0 est dans l’archive de reprise locale facultative, hors dépôt. Si tu l’utilises, garde sa copie de travail et ses binaires de test séparés de la version livrée.

## Comportements à préserver

- **Chiffres** — Chaque profil classé pèse autant dans la moyenne des divisions Solo/Duo. Les PL départagent les profils. Le taux global divise les victoires par les parties enregistrées, dédupliquées par identifiant et par compte. Les variations de PL mesurent les écarts entre relevés comparables. Ne déduis aucun MMR caché ou gain par partie entre deux relevés espacés.
- **Historique** — La synchronisation demande les 20 derniers identifiants. « Parties précédentes » récupère jusqu’à 20 parties supplémentaires par clic. Les anciens résultats sans détail peuvent compter dans le total global sans être attribuables à un champion. La maîtrise est indépendante des filtres. Un changement d’identité ou de région ne doit pas mélanger deux historiques.
- **Réseau** — Garde les appels bloquants hors du fil de l’interface. Respecte les limites et `Retry-After`. Écarte les réponses devenues obsolètes après changement de clé, de profil ou de partie. Conserve les fonctions locales utilisables hors ligne.
- **Scout** — Accepte les modes League exposés par Spectator v5, hors TFT. Conserve les équipes et sous-équipes fournies par Riot. Ne recherche pas les joueurs masqués ou les bots. Les résultats des autres joueurs restent en mémoire. Vérifie les [règles Riot](https://developer.riotgames.com/docs/lol) lors des changements d’intégration.

## Comptes, clés et changement de machine

- Le coffre natif `%LOCALAPPDATA%\LeagueDesk\vault.sqlite` utilise Windows DPAPI dans le contexte de l’utilisateur. Conserve l’original sur l’ancien PC. Un clone Git ne transporte pas les profils et une copie du coffre peut être illisible sur un autre PC. L’ancienne base Tauri peut contenir des secrets en clair.
- Ne mets jamais dans Git, le chat, les captures, les journaux ou les archives de publication de mots de passe, clés Riot, jetons, bases personnelles ou identifiants réels. Utilise des profils fictifs. Laisse l’utilisateur saisir ses secrets dans les interfaces prévues.
- Le sélecteur transmet un choix au client Riot. La session active peut être différente. Préserve la sélection explicite, les options séparées de saisie et de soumission et le contrôle de l’application cible. MFA, CAPTCHA et régénération de clé restent manuels. Le gestionnaire peut ouvrir le portail et valider une clé de remplacement.
- Distingue clairement tests automatisés, simulations, contrôles visuels et essais avec le client réel. Ne lance aucune connexion réelle pour un simple test de compilation.

## Git, documentation et releases

- Pour une fonctionnalité, pars d’une branche dédiée sur une base à jour. Relis le diff et lance `git diff --check`. Préserve les changements indépendants. Ne publie, ne fusionne et ne crée de release que dans le périmètre demandé.
- Pour une version, aligne `native/Cargo.toml`, `native/Cargo.lock`, les guides FR/EN, le README racine et les visuels concernés. Ajoute `docs/releases/vX.Y.Z.md`. Actualise `AGENTS.md` si les consignes ou les repères de reprise changent.
- **Déclencheur de publication** — [Le workflow Windows](.github/workflows/release.yml) réagit aux changements de `docs/releases/v*.md` sur `main` et au lancement manuel sur `main`. Évite de modifier les anciennes notes pour une simple correction documentaire.
- Après une fusion de version demandée, surveille GitHub Actions. Vérifie que le tag cible le commit de fusion et que la release contient le ZIP x64 et son fichier `.sha256`. Compare le SHA-256 du téléchargement, ouvre l’archive et vérifie les deux exécutables, les guides et les images. Rapporte les liens, les tests et les limites observées.

## Pistes et décisions

- **0.8.1 · Fiabilité** — Périmètre validé. Conserver les tests de file, de fin de partie et de confidentialité dans `sync.rs` et `reliability_tests.rs`. Une cible de rendu reproductible reste à envisager séparément.
- **0.9.x · À confirmer** — Voir la [feuille de route](docs/feuille-de-route.md) pour le transfert portable sans identifiants de connexion, les groupes et notes privées, la comparaison et les bilans périodiques.
