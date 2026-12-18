# League Desk 0.8.1 · Plan de fiabilité

Plan validé le 18 décembre 2026. La 0.8.1 est compilée localement sur la branche de développement. [Notes de version](releases/v0.8.1.md) · [Suites proposées](feuille-de-route.md)

## Bilan de la candidate 0.8.1

- 91 tests automatisés réussis et deux tests Windows réussis séparément, avec Explorer et le client Electron installé. Le test du client vérifie son chemin et sa signature, sans l’ouvrir. Le propriétaire a confirmé le remplissage des deux champs sur le client réel. La connexion complète et le suivi en direct restent à valider.
- Les deux séquences de fin de partie décrites plus bas lancent désormais chacune une tâche en simulation. Les tests couvrent aussi la relance de deux profils sur 18, les réponses 401, 403 et 429 simulées, la fiche retardée, une relance manuelle concurrente et les écritures refusées.
- La copie de rendu 0.8.1 a rouvert le coffre fictif de la 0.8.0, contrôlé les 2 160 résultats avant et après sauvegarde, simulé le sélecteur au clavier et produit 32 rendus hors ligne. Échantillon relu en FR et EN, incluant la taille minimale et le scout compact. Le générateur reste hors dépôt. Une cible dédiée de développement pourra reprendre le rendu hors écran avec Iced et Tiny Skia, un coffre temporaire et les téléchargements neutralisés.
- La version installée de Riot utilise `RiotClientElectron\Riot Client.exe`. Le filtre de la 0.8.0 n’acceptait que RiotClientUx et la comparaison brute échouait aussi en présence de séparateurs de chemin différents. Utiliser **Paramètres → Vérifier le formulaire** pour contrôler l’accès aux champs sans saisie.

### Mesures exploratoires

Trois séries de 60 s par version, en compilation optimisée, sur 18 profils fictifs. Médianes des temps CPU du processus, des mémoires privées moyennes et des pics de mémoire résidente relevés toutes les 250 ms. Les trois scénarios tournent en parallèle dans des processus séparés, chacun avec son propre coffre. Le programme appelle `tick` toutes les 380 ms et construit la vue sauf en mode réduit. La file injecte une réponse fictive toutes les trois secondes. Aucun affichage de fenêtre, appel Riot ou téléchargement d’image.

| Scénario | Temps CPU 0.8.0 → 0.8.1 | Mémoire privée en Mio | Pic résident en Mio |
| --- | --- | --- | --- |
| Vue au repos | 109 → 94 ms | 3,28 → 3,22 | 11,59 → 11,63 |
| Fenêtre absente | 31 → 47 ms | 3,36 → 3,36 | 11,59 → 11,63 |
| File simulée | 172 → 234 ms | 4,94 → 4,97 | 16,11 → 16,21 |

Les temps CPU de la file varient de 141 à 266 ms sur la candidate. La hausse médiane de 62 ms sur une minute mérite un contrôle avec l’interface réelle avant toute conclusion. Les chiffres caractérisent la copie de test intermédiaire de chaque version.

**Priorité recommandée** — Garantir qu’une partie terminée déclenche une vérification, même après une coupure réseau. Permettre ensuite de repérer et relancer les seuls profils en échec sur un lot de 18.

## Reprise sur le nouveau PC

La branche locale `feature/0.8.1-fiabilite` part de `5ccbbfc`, identique à `origin/main` après récupération des tags. Seul [AGENTS.md](../AGENTS.md) a changé depuis le tag [v0.8.0](https://github.com/Neruaka/LOL-account-Manager/releases/tag/v0.8.0) à `d063396`. Les manifestes Cargo et la dernière publication GitHub indiquent 0.8.0.

| Vérification locale | Résultat |
| --- | --- |
| Outils disponibles | Git 2.55.0.windows.5, Rust stable et Cargo 1.93.1, cible x64 MSVC, rustfmt et Clippy installés, Visual Studio 2022 Community avec C++, SDK Windows 10.0.26100.0 |
| Format et tests | Format conforme. 74 tests réussis, un ignoré puis réussi séparément avec Explorer. Total de 75 réussites |
| Compilation verrouillée | `league-desk.exe` et `play-league.exe` produits dans `native/target/release/`. En-têtes PE x64 vérifiés pour les deux |
| Simulation de stockage | Coffre SQLite et DPAPI temporaire. 18 profils dont 4 non classés, 120 résultats uniques par profil, 100 fiches conservées par profil. Après réouverture et réenregistrement, 80 victoires sur 120 par profil, soit 1 440 sur 2 160 |
| Interface hors ligne | 30 rendus Iced sur une copie de test séparée, avec initiales et sans téléchargement. Inspection d’un échantillon FR/EN des comptes, détails, paramètres, sélecteur et quatre démos du scout. Navigation, recherche et F2 simulées sans lancement |
| Client installé | Riot Client détecté par ses métadonnées, signature Windows valide. Aucun essai de connexion, de saisie réelle, de clé personnelle ou de partie réelle |

Les simulations complémentaires utilisent un programme temporaire hors dépôt. Elles ne font pas partie des 75 tests. Elles ne couvrent ni une migration depuis une ancienne version, ni les interactions physiques avec les fenêtres. La validation n’implique aucun transfert du coffre personnel depuis l’ancien PC.

### Défaut reproduit sur la 0.8.0

Dans [le traitement de Live](../native/src/main.rs#L718), le résultat du dernier sondage remplace la partie précédente, y compris si le sondage échoue. La fin de partie est déduite des deux derniers sondages. Une erreur intermédiaire efface donc l’information nécessaire.

Pour reproduire hors réseau, créer un `Desk` en mémoire avec un profil fictif suivi, différer le sondage automatique, bloquer la distribution des tâches et injecter un `ResultMsg::Live` par appel à `tick`, à génération constante. Compter les éléments de `pending_sync` avant tout départ réseau.

| Séquence injectée | Observé en 0.8.0 | Attendu en 0.8.1 |
| --- | --- | --- |
| Partie 42 → aucune partie | 1 tâche | 1 tâche |
| Partie 42 → délai réseau dépassé → aucune partie | 0 tâche | 1 tâche |

Deux risques supplémentaires ressortent de la revue du code. Un historique synchronisé avant l’arrivée du résultat peut sembler à jour. Une erreur tardive de synchronisation peut aussi concerner l’ancienne identité d’un profil réaffecté. Ces hypothèses restent à tester.

## Ordre de réalisation proposé

### 1. Protéger la file et le suivi après partie

- Ajouter d’abord les deux scénarios ci-dessus à la suite Rust. Fournir une horloge contrôlable et des réponses simulées. Neutraliser le téléchargement des illustrations et les sondages automatiques dans ces tests.
- Conserver en mémoire la dernière partie confirmée par profil, indépendamment de la dernière erreur affichée. Un échec réseau seul ne signale jamais une fin. Une transition directe de A vers B déclenche une vérification de A et garde B comme partie active.
- Après la fin, demander les 20 derniers identifiants par la file existante. Confirmer le résultat uniquement après enregistrement réussi et présence de la fiche précise dans [Record](../native/src/stats.rs). Vérifier sur des exemples simulés puis réels la correspondance entre plateforme, identifiant Spectator et identifiant Match v5. Sans identifiant exploitable, effectuer une seule actualisation et indiquer que le résultat reste à confirmer.
- Si la fiche manque, proposer jusqu’à trois relances avec des délais successifs de 30, 60 puis 120 secondes après chaque réponse. Déclencher ces tâches depuis `tick`, sans bloquer l’interface. Respecter les pauses Riot et la file commune. Ne pas compter une tâche démarrée avant la fin. Après épuisement, afficher « Résultat indisponible » et permettre une nouvelle demande manuelle.
- Écarter succès et erreurs obsolètes avant tout changement du bilan. Associer une tâche à la génération de clé, à l’identité du profil et, si nécessaire, à la partie attendue. Annuler les attentes obsolètes sur suppression, réaffectation, changement de région ou de PUUID. Une nouvelle partie ne doit jamais hériter de la confirmation de la précédente.

### 2. Afficher le bilan et relancer les échecs

- Proposer un bilan de session en mémoire, sans modification du format du coffre. Réutiliser la file et son unique tâche active. Distinguer les actualisations récentes du chargement des parties précédentes.
- Dans **Comptes**, calculer le bilan sur tous les profils concernés, y compris ceux masqués par la recherche. Afficher l’état sur la carte et dans **Détails**, séparément du suivi en direct et de la date de dernière réussite.
- Distinguer les profils sans demande, en file, en cours, suspendus, synchronisés, en échec, en attente d’un résultat ou avec résultat indisponible. Une écriture refusée par le coffre empêche de déclarer une réussite.
- L’action **Relancer les échecs / Retry failed** ne reprend que les actualisations en échec. La désactiver dès la remise en file. Les pauses de clé, les délais de débit et l’attente d’un résultat disposent de leur propre reprise.

### 3. Clarifier la clé et le diagnostic

- Compléter l’état déjà visible dans **Paramètres** par la date du dernier contrôle réussi de la clé enregistrée. Distinguer absence, contrôle en cours, refus et indisponibilité réseau. L’aperçu d’une autre clé ne modifie pas cet état. Ne déduire aucune heure d’expiration.
- Construire un diagnostic local avec une liste fermée de champs autorisés. Limiter le contenu à la version, aux nombres de tâches par état, au délai de reprise et aux catégories d’erreur. Exclure messages bruts, chemins, profils, identifiants de partie, clés, contenu du presse-papiers et données de connexion. Aucun envoi automatique.
- Maintenir le rappel de vérification du Riot ID au lancement. Le profil choisi ne prouve pas l’identité de la session active. Conserver les options de saisie et de soumission distinctes, désactivées par défaut.

## Répartition multi-agent

| Responsable | Fichiers et livrable |
| --- | --- |
| Intégration | [main.rs](../native/src/main.rs), contrats de messages, invalidation et sauvegarde. Fixer la définition des états et de la relance avant le travail parallèle. Garder la main sur Cargo, Git et GitHub |
| Données | [sync.rs](../native/src/sync.rs), [keys.rs](../native/src/keys.rs), [riot.rs](../native/src/riot.rs). Suivi de session, délais, filtrage des réponses et tests simulés |
| Interface | [ui.rs](../native/src/ui.rs), [lang.rs](../native/src/lang.rs). Vues FR/EN, contrôles au clavier, écran étroit, états vide et hors ligne |
| Validation | Relecture indépendante du diff, contrôle du diagnostic, du coffre et des scénarios ci-dessous. Signaler les écarts avec le fichier et la séquence de reproduction |

Un seul auteur par fichier à la fois. Proposer `Msg::RetryFailed` et une méthode de lecture `Desk::sync_status(id)` partagée par les cartes et le bilan. Garder l’état transitoire hors de `Data`. Réunir les changements avant le passage Cargo complet.

## Critères d’acceptation à exécuter pendant le développement

| Scénario | Résultat vérifiable |
| --- | --- |
| 18 profils, deux pannes, filtre masquant les échecs, double clic | 16 réussites et 2 échecs, exactement 2 reprises, puis 18 réussites. Aucun doublon |
| Partie terminée, résultat retardé, autre partie présente dans l’historique | Seule la fiche attendue confirme le résultat. Une victoire n’est comptée qu’une fois, même après réouverture |
| Résultat toujours absent | Au plus quatre contrôles automatiques par fin identifiée. Aucun contrôle supplémentaire après l’échéance finale |
| Actualisation déjà active ou page ancienne en cours | Le résultat tardif est recherché après la tâche en cours. Les anciennes fiches ne remplacent ni le rang ni les matchs récents |
| 401 et 403 simulés, remplacement refusé puis accepté | Pause, ancienne clé préservée, reprise unique des tâches pertinentes. Une réponse de l’ancienne génération est ignorée |
| 429 simulé avec et sans Retry-After, panne réseau | Aucun appel avant la fin du délai applicable. Aucun faux refus de clé. Les données locales restent consultables |
| Réaffectation, suppression, changement de clé ou de partie, échec de sauvegarde | Aucune contamination entre profils, aucun succès fictif, aucune réactivation d’une tâche périmée |
| Diagnostic et confidentialité | Injecter des marqueurs fictifs dans tous les champs sensibles et dans les erreurs. Vérifier leur absence dans le texte produit |
| Affichage et clavier | FR par défaut et EN à 1120 × 740 et 930 × 550. Sélecteur avec recherche, flèches, F2 et Échap. Scout 5v5, ARAM, Arène et Swarm à 560 × 690 et 430 × 360 en compact |
| Coût CPU et mémoire | Comparer 0.8.0 et candidate sur le même PC, en mode release, avec les mêmes 18 profils fictifs. Mesurer sur 60 s au repos, en zone de notification et pendant une file simulée. Consigner temps CPU, mémoire privée et pic, répéter trois fois |

Pour l’essai réel ultérieur, vérifier les [règles Riot](https://developer.riotgames.com/docs/lol) avant toute modification d’intégration. Avec l’accord du propriétaire, lui laisser la connexion, la MFA et la saisie de clé. Observer le profil choisi, l’ouverture du scout, la fin de partie puis l’arrivée du résultat. Relever uniquement les délais et états anonymes. Ne jamais rechercher les identités masquées ou les bots.

## Validation finale et limites du périmètre

Depuis la racine, sur une session Windows avec Explorer, reproduire les contrôles suivants.

```powershell
Set-Location native
cargo fmt --check
cargo test --locked --release
cargo test --locked --release tray::tests -- --ignored
cargo build --locked --release --bins
Set-Location ..
git diff --check
```

Étudier séparément une cible de rendu hors ligne réutilisable avec données fictives, exclue des binaires livrés. Reporter les fonctions de mobilité et d’organisation à la discussion sur la 0.9.0.

Lorsque la version sera demandée, aligner les manifestes, les guides FR/EN, le README racine et les visuels. Réserver les notes dans `docs/releases/` à cette étape, car leur arrivée sur `main` déclenche le [workflow de publication](../.github/workflows/release.yml). La fusion et la publication de la série 0.8.x ont été demandées après validation.
