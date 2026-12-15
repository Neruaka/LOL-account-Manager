# League Desk 0.3.0 pour Windows

[Guide technique en anglais](README.md)

## Choisir un compte

1. Extrais l’archive et garde les deux exécutables dans le même dossier. Ouvre **league-desk.exe**. L’interface est en anglais.
2. Pour récupérer tes anciens comptes, utilise **Import previous accounts** avant d’ajouter un profil. Sinon, clique sur **Add account** et indique séparément le nom de jeu, le tag et le serveur. Les identifiants de connexion et la clé API sont facultatifs.
3. Lance **Play League.exe** et choisis un profil à la souris ou avec les touches **1 à 9**. Le raccourci de l’application permet de choisir avant le lancement. Si tu ouvres League directement, la détection peut intervenir après la connexion.
4. Si le client est introuvable, ouvre **Settings** et renseigne le chemin complet vers `RiotClientServices.exe`. Le bouton **Quit** ferme complètement le gestionnaire. La croix laisse l’application active dans la zone de notification.

## Réutiliser la session Riot

Sur ton PC personnel, active **Rester connecté** dans Riot Client pour le compte souhaité. Dans League Desk, ouvre **View** sur ce profil et coche **Quick launch with Riot’s remembered session**. Un seul profil peut utiliser cette option. Après un lancement réussi, le sélecteur se ferme et Riot Client peut réutiliser sa session.

**Vérifie le Riot ID affiché avant de cliquer sur Jouer.** League Desk ne connaît pas l’identité de la session Riot active. Si tu changes de compte dans Riot Client, mets aussi à jour le profil de lancement rapide. [Riot explique le fonctionnement de son lanceur PC](https://support.riotgames.com/fr-fr/riot/client/riot-client-faq).

Pour un autre profil, le sélecteur reste affiché avec les informations du compte choisi. Déconnecte le compte précédent si nécessaire, puis connecte-toi dans le client avec tes identifiants ou [le QR code de Riot Mobile](https://support.riotgames.com/fr-fr/riot/account/logging-into-the-riot-client-with-a-qr-code). Riot garde la gestion de la double authentification. Le gestionnaire ne change pas automatiquement de session, ne saisit pas le mot de passe et ne récupère aucun jeton de connexion.

## Remplacer la clé API

Les [clés de développement Riot](https://developer.riotgames.com/docs/portal) expirent toutes les 24 heures. Pour un projet privé, tu peux demander une clé personnelle en enregistrant ton produit sur le portail.

- Dans **Settings**, active si tu le souhaites **Open the portal once when Riot denies the saved key**, puis clique sur **Save settings**. Le navigateur pourra s’ouvrir une fois par épisode de refus, même si le gestionnaire est réduit.
- Le gestionnaire vérifie la clé au démarrage puis toutes les heures après un contrôle réussi. Un refus 401 ou 403 suspend les requêtes. Il peut aussi s’agir d’un problème de droits. Une panne réseau ou une limitation de débit ne provoque pas de renouvellement.
- Clique sur **Open developer portal** pour ouvrir le site manuellement. Régénère la clé sur le portail Riot et copie-la. Le site conserve cette étape.
- Clique sur **Paste & activate**. Cette action lit une fois le presse-papiers, vérifie le format puis teste la clé auprès de Riot. En cas de succès, l’application la chiffre, l’enregistre et reprend les synchronisations en attente pendant cette session. Si la clé est refusée, l’ancienne reste enregistrée.
- Tu peux aussi coller la clé dans le champ masqué puis cliquer sur **Save settings**. **Validate key** teste la clé sans remplacer celle qui est enregistrée. Vider le champ et enregistrer retire la clé.

Pour récupérer le classement et les parties récentes, ouvre **View → Sync now**. Le suivi des parties s’active dans **Edit** et l’ouverture automatique du compagnon dans **Settings**.

## Protéger tes données

Le coffre local se trouve dans `%LOCALAPPDATA%\LeagueDesk\vault.sqlite`. Windows chiffre son contenu pour ton compte utilisateur. Une session Windows déverrouillée permet d’y accéder. La copie du fichier vers un autre PC ne garantit pas sa récupération.

L’import lit `%APPDATA%\com.nerua.lolaccountmanager\lol-account-manager.sqlite`. **Le fichier original et ses sauvegardes restent en clair.** Ferme l’ancienne application et vérifie les profils importés après avoir relancé League Desk. Si le nouveau coffre possède déjà une clé, elle reste prioritaire.

Les boutons de copie des identifiants demandent à Windows d’exclure la copie de l’historique et du partage cloud. Le gestionnaire essaie d’effacer cette copie après 30 secondes si elle est encore présente. Ce nettoyage ne concerne pas la clé copiée depuis ton navigateur. Ne publie jamais de clé, de mot de passe ou de base de données.

## Compiler depuis GitHub

Utilise une version stable récente de Rust pour Windows x64, les outils C++ de Visual Studio avec le SDK Windows ou une chaîne MinGW-w64 compatible. Dans le dossier `native`, exécute les commandes suivantes.

```powershell
cargo test --locked --release
cargo build --locked --release
```

Les exécutables sont dans `target\release`. Seul `play-league.exe` peut être renommé en `Play League.exe`. Le [guide technique](README.md) détaille les tests Windows et le stockage. Cette préversion est non signée et indépendante de Riot Games.
