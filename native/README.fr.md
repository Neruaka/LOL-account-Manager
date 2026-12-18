# League Desk 0.8.5 pour Windows

[Guide technique en anglais](README.md)

## Aperçu

[Télécharger pour Windows x64](https://github.com/Neruaka/LOL-account-Manager/releases/download/v0.8.5/LeagueDesk-0.8.5-Windows-x64.zip) · [Notes de version](https://github.com/Neruaka/LOL-account-Manager/releases/tag/v0.8.5) · [Sélecteur](images/picker-art.png) · [Personnalisation](images/edit.png) · [Paramètres](images/settings081.png)

![Tableau de bord avec quatre profils fictifs](images/art.png)

Les profils, rangs et résultats illustrés sont fictifs.

## Mise à jour

1. Si tu utilises déjà League Desk, choisis **Quitter** dans la zone de notification. Copie `%LOCALAPPDATA%\LeagueDesk\vault.sqlite` dans un dossier privé avant la mise à jour.
2. Extrais les deux exécutables dans un nouveau dossier et lance **league-desk.exe** avec le même compte Windows. Le coffre de la version précédente est repris automatiquement. L’import concerne uniquement l’ancienne application Tauri.
3. Vérifie tes profils et ouvre **Statistiques**. Les historiques existants alimentent les compteurs. Une ancienne version peut effacer les nouveaux cumuls si elle réenregistre le coffre.

## Choisir un compte

1. Extrais l’archive et garde les deux exécutables dans le même dossier. Ouvre **league-desk.exe**. Le français est activé par défaut. Les boutons **FR** et **EN** en bas de la barre latérale enregistrent immédiatement la langue du gestionnaire, du sélecteur, du suivi en direct et du menu de notification.
2. Pour récupérer tes anciens comptes, utilise **Importer mes anciens comptes** avant d’ajouter un profil. Sinon, clique sur **Ajouter un compte** et indique séparément le nom de jeu, le tag et le serveur. Les identifiants de connexion et la clé API sont facultatifs.
3. Lance **Play League.exe** et choisis un profil à la souris ou avec les touches **1 à 9**. Le raccourci de l’application permet de choisir avant le lancement. Si tu ouvres League directement, la détection peut intervenir après la connexion.
4. Si le client est introuvable, ouvre **Paramètres** et renseigne le chemin complet vers `RiotClientServices.exe`. Le bouton **Quitter** ferme complètement le gestionnaire. La croix laisse l’application active dans la zone de notification.

## Sélecteur par champion

Dans **Play League → Par champion**, tape un nom complet ou choisis une suggestion. Sélectionne tout l’historique ou les 7, 30 ou 90 derniers jours. Le minimum de parties vaut 10 par défaut. Les comptes sous ce seuil restent sélectionnables après les profils classés.

Le taux de victoire départage les profils, puis le nombre de parties. Avec Evelynn, 30 victoires en 50 parties passent devant une seule victoire en une partie au seuil de 10. Compare le KDA et la dernière date connue, puis choisis explicitement le profil avec Entrée ou la souris. **Par profil** rétablit la recherche habituelle.

![Exemple sur données fictives](images/v082.png)

## Synchronisation à la carte

Dans la liste des comptes, choisis **Échecs** ou **Jamais synchronisés**, puis coche des profils ou **Visibles**. Le bouton **Synchroniser (n)** inclut les profils cochés avant un changement de filtre. Chaque compte apparaît une seule fois dans la file.

**Pause** laisse finir la synchronisation en cours. **Reprendre** respecte le délai imposé par Riot et le blocage éventuel de la clé. La pause et la sélection sont temporaires. Les cartes indiquent l’ancienneté des données et la fiche affiche la date de synchronisation.

![Exemple sur données fictives](images/v083.png)

## Bilan de session et calendrier interactif

Dans **Progression → Activité**, clique sur une case pour ouvrir les parties terminées ce jour-là, en heure locale. **Aujourd’hui** revient au jour courant. **7 derniers jours** inclut aujourd’hui et les six jours précédents. Le bilan sous le calendrier regroupe tous les comptes et compte une partie une fois par profil.

Les séries et les PL nets sont propres à chaque profil. Le bilan affiche le temps de jeu connu et signale les résultats sans date à part. Les PL comparent le premier et le dernier relevé de la période. Un passage non classé ou un changement d’année UTC interrompt la comparaison. Aucune variation n’est attribuée à une partie précise.

![Exemple sur données fictives](images/v084.png)

## Mode streamer

Active **Paramètres → Mode streamer** avant de partager ton écran. Le réglage s’applique immédiatement et reste enregistré dans le coffre. Les profils deviennent **Compte 01**, **Compte 02**… selon leur ordre dans le coffre. La recherche par alias ou région reste disponible. Le scout numérote les autres joueurs.

League Desk masque les identifiants, les icônes de profil, les champs de connexion, la clé API, le chemin du client et le détail des erreurs. Les recherches sont effacées au changement de mode. Désactive le mode hors diffusion pour ajouter ou modifier un compte ou copier ses identifiants.

Le mode agit uniquement dans League Desk. Les rangs, champions, régions et résultats restent visibles. Le texte que tu tapes dans la recherche reste visible. Les fenêtres Riot et le contenu déjà présent dans le presse-papiers restent indépendants.

![Exemple sur données fictives](images/v085.png)

## Progression

![Progression, objectif et activité sur des comptes fictifs](images/progress.png)

1. Ouvre **Progression** et sélectionne un profil dans la liste ou clique sur une ligne du comparatif. Choisis un objectif Solo/Duo. Le coffre l’enregistre pour ce compte. La mention **Objectif atteint** apparaît lorsque le profil atteint ou dépasse la division choisie.
2. Choisis **7, 30 ou 90 jours** pour la courbe, les variations de PL et le comparatif. Chaque synchronisation de rang réussie fournit un relevé. La version précédente fournit au plus le dernier rang daté. Il faut deux relevés dans la période pour tracer la courbe.
3. Le tableau compare le rang actuel, les gains et pertes observés, le taux de victoire et la durée sur la période. Le temps total additionne toutes les parties connues avec une durée. La série actuelle correspond aux derniers résultats datés du compte, tous modes confondus.
4. Le calendrier regroupe les parties de tous tes comptes sur 13 semaines, du lundi au dimanche, en heure locale. Survole une case pour voir la date et le nombre de parties. Le contour clair marque aujourd’hui.

Les gains et pertes additionnent les écarts positifs et négatifs entre relevés successifs. Une promotion de Or I 89 PL à Platine IV 16 PL donne +27 PL. Les divisions valent 100 PL jusqu’à Maître. Maître, Grand Maître et Challenger partagent ensuite le même compteur de PL. Une période sans classement ou un changement d’année UTC interrompt la série de relevés. Deux synchronisations espacées ne permettent de connaître que la variation nette entre elles. Aucune variation par partie n’est inventée.

## Sélecteur au clavier

![Recherche d’un profil avant le lancement](images/picker-search.png)

**Play League.exe** ouvre les profils avec les favoris en tête. La dernière partie connue indique le champion, le résultat et la date. La variation de PL porte sur les deux derniers relevés comparables.

| Touche | Action |
| --- | --- |
| Tab ou / | Accéder à la recherche par profil, Riot ID ou serveur |
| ↑ / ↓, Début / Fin | Parcourir les résultats |
| Entrée | Choisir le profil sélectionné |
| F2 | Épingler ou retirer des favoris |
| 1 à 9 | Choisir un résultat hors saisie de texte |
| Échap | Fermer le sélecteur |

La recherche agit au fil de la frappe. Le choix du profil conserve les réglages de connexion existants.

## Synchronisation et tri

Dans **Comptes**, clique sur **Tout synchroniser**. Tous les profils rejoignent la file, même si la recherche en masque certains. Chaque compte est traité à son tour. Une nouvelle demande pour un profil déjà en attente ne crée pas de doublon. Le compteur affiche les profils restants et, si Riot impose une pause, le délai de reprise. La carte affiche la dernière synchronisation réussie. Quitter complètement l’application interrompt la file.

Le bilan de session compte tous les profils concernés, y compris ceux masqués par la recherche. **Relancer les échecs** remet uniquement les actualisations en échec dans la file. Le suivi en direct, les parties précédentes et la dernière synchronisation réussie restent distincts. Le bilan disparaît à la fermeture complète.

![Deux échecs sur 18 comptes fictifs](images/sync081.png)

Après une fin de partie détectée, League Desk vérifie l’historique même si un sondage a échoué entre-temps. Si la fiche attendue manque, il attend 30, puis 60, puis 120 secondes après chaque réponse avant de réessayer. Les limites Riot peuvent prolonger ces délais. Sans identifiant exploitable, il n’effectue qu’une vérification. **Résultat indisponible** signifie que la partie n’a pas pu être confirmée. Réessaie dans **Détails → Synchroniser**. En cas d’échec réseau, utilise **Relancer les échecs**.

- **Favoris** reprend l’ordre habituel. **Rang** classe par division Solo/Duo puis PL. **Taux de victoire** utilise toutes les parties enregistrées du compte. **Région** regroupe les serveurs et **Récents** utilise les lancements enregistrés sur ce PC. Ces tris ne modifient pas les raccourcis du sélecteur.
- Dans **Paramètres**, coche **Synchroniser tous les comptes au démarrage de League Desk** et enregistre pour automatiser la première passe avec ta clé Riot. L’option est désactivée par défaut.
- **Vérifier sur GitHub** compare la version locale à la dernière version stable publiée. Ouvre la page proposée si une mise à jour existe. Le téléchargement et l’installation restent manuels. La vérification ne transmet ni identifiants Riot ni clé API à GitHub.

**Paramètres** affiche le dernier contrôle réussi de la clé enregistrée pendant cette session. Une clé testée en aperçu ne remplace pas cette indication. Le **Diagnostic local** affiche la version, les compteurs et le délai Riot, sans identifiant ni erreur brute. Aucune transmission automatique.

![Vérification du formulaire et diagnostic local](images/settings081.png)

## Statistiques et champions

Ouvre **Comptes → Détails → Synchroniser** pour actualiser un profil avec ta clé Riot. Dans **Statistiques**, le bouton **Par champion** ouvre la recherche. Les données déjà enregistrées sont consultables hors ligne.

### Statistiques

![Classement sur quatre comptes fictifs](images/stats.png)

- **Comptes** inclut tous les profils du coffre. Le tableau classe les comptes par rang Solo/Duo officiel puis par PL. Les comptes non classés et non synchronisés figurent à la fin.
- **Rang moyen** donne un poids identique à chaque profil classé. Les divisions officielles sont prises dans l’ordre de Fer IV à Diamant I, puis Maître, Grand Maître et Challenger. La moyenne est arrondie à la division la plus proche, vers le haut en cas d’égalité. Les PL servent à départager les comptes au classement. Aucune estimation du MMR caché.
- **Victoires** divise les victoires cumulées par les parties enregistrées, tous modes LoL confondus. Par exemple, 1 victoire sur 1 et 4 sur 9 donnent 5 sur 10, soit 50 %. Un tiret indique qu’aucun résultat n’est disponible. Une partie identifiée n’est comptée qu’une fois par compte.

[Exemple sur 18 comptes fictifs](images/stats18.png) · 14 sont classés et donnent un rang moyen Émeraude III. Les 144 victoires sur 216 parties donnent un taux global de 66,7 %.

### Champions

Le top 10 classe les champions par nombre de parties enregistrées. Combine la saison, la période (7, 30, 90 ou 365 jours ou tout l’historique) et le mode de jeu. La saison annuelle vient de la version de jeu ou, pour une ancienne partie sans version, de son année de fin en UTC. Les filtres s’appliquent à la page **Champions**.

Le meilleur compte est celui qui a le meilleur taux de victoire avec ce champion. Le nombre de parties départage les égalités. Vérifie le volume avant de comparer deux profils. Le KDA divise les éliminations et assistances cumulées par les morts cumulées. Le niveau et les points de maîtrise proviennent du dernier relevé Riot disponible, toutes saisons confondues.

Après une synchronisation, utilise **Détails → Parties précédentes** pour charger jusqu’à 20 parties supplémentaires par clic. Ces parties complètent les statistiques sans remplacer la liste des parties récentes. Le coffre conserve les résultats, le champion, le mode, la saison, la date, la durée et les scores de ton profil. Les anciennes victoires sans fiche détaillée restent dans les cumuls globaux. Elles rejoignent les statistiques par champion lorsque la fiche est récupérée. Les portraits de Data Dragon sont mis en cache et remplacés par des initiales si nécessaire.

![Liste des champions déjà joués](images/champions.png)

Dans cet exemple, une recherche sur **Evelynn** retrouve les profils **Principal** et **Jungle**. Clique sur **Détails** pour consulter un historique ou sur **Jouer** pour choisir le profil. Pour un nom exact, chaque carte indique les performances du champion sélectionné sur le profil. Une recherche partielle propose des champions et des cartes générales.

![Recherche d’Evelynn avec les cartes des comptes correspondants](images/evelynn.png)

Sélectionne un champion ou saisis son nom. La recherche ignore les majuscules, espaces et apostrophes. Un nom exact est prioritaire. Les noms utilisés par l’historique et le suivi en direct sont regroupés pour Wukong, Nunu & Willump et Renata Glasc.

Le gestionnaire reprend l’historique local et les parties importées. Chaque synchronisation demande les 20 derniers identifiants de partie. Le suivi en direct retient aussi le champion du compte suivi dès qu’il est identifié. Le résultat entre dans le taux après synchronisation de la partie terminée. Les champions et résultats restent dans le coffre chiffré même après la sortie des 100 dernières fiches détaillées. La recherche ne couvre pas les parties que l’application n’a jamais observées. Changer d’identité ou de région réinitialise ces données du profil.

## Cartes et personnalisation

- Dans **Détails → Modifier**, choisis un nom de profil et l’une des six couleurs, ou laisse **Auto**. Clique sur **Enregistrer**. L’étoile place tes favoris en tête. Dans chaque groupe, le dernier profil lancé apparaît en premier.
- La barre sous chaque rang résume les 20 dernières parties, de la plus récente à la plus ancienne. Le vert indique une victoire, le rose une défaite et le gris une partie manquante. Les transitions entre pages durent 240 ms.
- **Détails → Synchroniser** actualise le rang, l’historique et l’identifiant de l’icône d’invocateur. Relance la synchronisation pour les anciens profils qui affichent leurs initiales.
- Au démarrage et après la synchronisation, les [images publiques de Riot](https://developer.riotgames.com/docs/lol#data-dragon) peuvent être téléchargées en arrière-plan, sans clé API ni identifiants de connexion. Les emblèmes proviennent de [l’archive officielle de League](https://static.developer.riotgames.com/docs/lol/ranked-emblems-latest.zip). Les images sont conservées hors du coffre, dans `%LOCALAPPDATA%\LeagueDesk\art`. Après 30 jours, le gestionnaire tente de les renouveler au prochain chargement. Supprimer un profil conserve ces images partagées. Tu peux vider ce dossier après avoir quitté l’application.
- Sans réseau, le gestionnaire affiche les images disponibles, les initiales ou un symbole générique. Redémarre pour relancer un téléchargement qui a échoué.

La limite de téléchargement de l’archive des rangs est de 96 Mio. Seules les images de rang sont retenues et les dix emblèmes réduits sont mis en cache dès le premier chargement. Les limites de taille des fichiers individuels restent en place. Les essais visuels utilisent des profils fictifs et le moteur de rendu de l’application. La connexion complète reste à confirmer.

![Historique de parties fictives](images/details-art.png)

## En direct

Ouvre **En direct → Démo**. Passe de 5v5 à ARAM, Arène ou Swarm sans compte, sans clé et sans client installé. Les données de démonstration restent en mémoire et ne sont jamais ajoutées aux comptes.

La fenêtre est redimensionnable. Clique sur **Compact** pour réduire les lignes et garder champions, sorts et rangs. Le mode complet présente les bilans Solo/Duo publics. La comparaison additionne victoires et défaites disponibles par équipe et précise la couverture. Elle ne prédit pas l’issue du match.

**Charger** demande les résultats récents d’un joueur visible à la fois, jusqu’à trois parties de matchmaking. Survole un résultat pour consulter son résumé. Les bots et joueurs masqués sont exclus. Les résultats restent en mémoire avec un cache de cinq minutes. Les données peuvent manquer si Riot refuse la requête ou limite le débit. Les portraits et icônes de sorts publics utilisent Data Dragon.

![Suivi compact en démonstration](images/compact.png)

![Exemple de suivi des deux équipes en 5v5](images/scout-fr.png)

Pour une vraie partie, renseigne une clé valide, active **Suivre les parties en direct** dans **Détails → Modifier**, enregistre puis synchronise le compte. Active l’ouverture au début d’une partie dans les paramètres si tu le souhaites. La fenêtre reste au premier plan. **Actualiser** relance la détection.

- La partie en cours passe en haut. Chaque ligne affiche le champion, les sorts reconnus, le nom visible et le rang solo si disponible, même dans une autre file.
- Tous les modes LoL renvoyés par Spectator v5 sont acceptés, sauf TFT. Aucun plafond de cinq joueurs. Les groupes suivent les identifiants d’équipe ou de sous-équipe transmis. Si Riot ne les fournit pas, les participants restent groupés sans inventer de duos. Une file inconnue affiche son code.
- Les joueurs masqués et les bots ne font pas l’objet de recherches de rang. Les rangs publics sont conservés en mémoire six heures. Un tiret indique une valeur indisponible ou sans objet. Une limite de requêtes peut différer le chargement.
- La disponibilité des parties personnalisées, temporaires et coopératives dépend de Riot. Le suivi ne lit aucun fichier du jeu et n’identifie aucun joueur masqué.

[Exemple Arène à huit équipes](images/scout-arena.png) · [Files de Riot](https://static.developer.riotgames.com/docs/lol/queues.json)

## Raccourci et changement de compte

Place le dossier à son emplacement définitif puis utilise **Paramètres → Créer un raccourci Bureau**. Le raccourci **League Desk - Play.lnk** ouvre le sélecteur avec `--play`. Un fichier existant est préservé. Si tu déplaces le dossier, supprime l’ancien raccourci puis recrée-le.

Si League est ouvert et que tu choisis un autre profil que celui du lancement rapide ou demandes la saisie automatique, le sélecteur garde ton choix pendant 90 secondes. Déconnecte-toi dans Riot et ferme League. Clique sur **Continuer** une fois League fermé ou sur **Annuler** pour abandonner. Le gestionnaire ne ferme aucune partie et ne te déconnecte pas.

## Réutiliser la session Riot

Sur ton PC personnel, active **Rester connecté** dans Riot Client pour le compte souhaité. Dans League Desk, ouvre **Détails** sur ce profil et coche **Lancement rapide avec la session Riot enregistrée**. Un seul profil peut utiliser cette option. Après un lancement réussi, le sélecteur se ferme et Riot Client peut réutiliser sa session.

**Vérifie le Riot ID affiché avant de cliquer sur Jouer.** League Desk ne connaît pas l’identité de la session Riot active. Si tu changes de compte dans Riot Client, mets aussi à jour le profil de lancement rapide. [Riot explique le fonctionnement de son lanceur PC](https://support.riotgames.com/fr-fr/riot/client/riot-client-faq).

Pour un autre profil, déconnecte le compte précédent si nécessaire. Tu peux te connecter avec tes identifiants ou [le QR code de Riot Mobile](https://support.riotgames.com/fr-fr/riot/account/logging-into-the-riot-client-with-a-qr-code). Le gestionnaire ne récupère aucun jeton de connexion.

## Remplissage du formulaire Riot (expérimental)

**Si les deux champs restent vides**, ouvre l’écran de connexion de Riot Client. Clique sur **Paramètres → Vérifier le formulaire**, puis remets cette fenêtre Riot au premier plan. Reviens dans Paramètres pour lire le résultat sous le bouton. Ce test n’utilise aucun identifiant, ne saisit rien et ne clique pas sur le bouton de connexion.

- Si le client reste introuvable, laisse le chemin vide pour la détection automatique ou indique le fichier `RiotClientServices.exe` de la bonne installation. Les interfaces Electron et RiotClientUx sont reconnues sous réserve des vérifications Windows.
- Si Windows ne voit pas deux champs compatibles, utilise la connexion manuelle. Si le test réussit, vérifie que la saisie est activée dans le profil. Le test vérifie les propriétés des champs, sans confirmer une connexion réelle.

Les deux options sont désactivées par défaut, y compris pour les comptes importés. Cette intégration Windows est indépendante de Riot. [Les conditions de Riot](https://www.riotgames.com/en/terms-of-service) interdisent les programmes d’automatisation non autorisés. Aucune approbation de cette fonctionnalité par Riot n’a été établie.

1. Dans **Détails → Modifier**, renseigne le nom de connexion et le mot de passe de ton compte. Le nom de connexion peut différer du Riot ID.
2. Coche **Remplir le formulaire du client Riot** pour remplir les deux champs au choix du profil. Laisse la deuxième option désactivée pour confirmer toi-même. Si tu coches aussi **Cliquer une fois sur « Se connecter »**, League Desk tentera une seule validation si un unique bouton de connexion français ou anglais est reconnu.
3. Clique sur **Enregistrer**. Le remplissage remplace le lancement rapide pour ce profil. Désactive **Rester connecté** dans Riot Client si tu alternes entre plusieurs comptes.
4. Si un autre compte est connecté, déconnecte-le dans Riot Client. Ouvre **Play League.exe** et choisis le profil. Place le formulaire Riot au premier plan sous 25 secondes par défaut. Le réglage **Paramètres → Délai de connexion (s)** accepte de 10 à 60 secondes. Tu peux annuler dans League Desk.
5. Termine la vérification demandée par Riot et contrôle le Riot ID affiché avant de jouer. Une demande de connexion ne confirme pas que Riot a accepté les identifiants.

League Desk vérifie l’emplacement de l’exécutable, sa signature Windows, l’éditeur et les champs accessibles du client. L’application interrompt l’opération si les contrôles ne sont pas concluants. Un changement de version ou de langue peut empêcher la détection. Utilise alors le mode manuel. Aucun fichier de session, aucune frappe globale et aucun presse-papiers ne sont utilisés par le remplissage automatique. La déconnexion, le CAPTCHA et la double authentification restent manuels.

Les tests locaux utilisent des formulaires simulés. Un essai utilisateur avec le client Electron a confirmé le remplissage des deux champs. Clique toi-même sur Jouer après avoir vérifié le compte actif.

## Remplacer la clé API

Les [clés de développement Riot](https://developer.riotgames.com/docs/portal) expirent toutes les 24 heures. Pour un projet privé, tu peux demander une clé personnelle en enregistrant ton produit sur le portail.

- Dans **Paramètres**, active si tu le souhaites **Ouvrir le portail une fois si Riot refuse la clé enregistrée**, puis clique sur **Enregistrer**. Le navigateur pourra s’ouvrir une fois par épisode de refus, même si le gestionnaire est réduit.
- Le gestionnaire vérifie la clé au démarrage puis toutes les heures après un contrôle réussi. Un refus 401 ou 403 suspend les requêtes. Il peut aussi s’agir d’un problème de droits. Une panne réseau ou une limitation de débit ne provoque pas de renouvellement.
- Clique sur **Portail développeur** pour ouvrir le site manuellement. Régénère la clé sur le portail Riot et copie-la. Le site conserve cette étape.
- Clique sur **Coller et activer**. Cette action lit une fois le presse-papiers, vérifie le format puis teste la clé auprès de Riot. En cas de succès, l’application la chiffre, l’enregistre et reprend les synchronisations en attente pendant cette session. Si la clé est refusée, l’ancienne reste enregistrée.
- Tu peux aussi coller la clé dans le champ masqué puis cliquer sur **Enregistrer**. **Vérifier la clé** teste la clé sans remplacer celle qui est enregistrée. Vider le champ et enregistrer retire la clé.

Pour récupérer le classement et les parties récentes, ouvre **Détails → Synchroniser**. Le suivi des parties s’active dans **Modifier** et l’ouverture automatique du compagnon dans **Paramètres**.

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

Les exécutables sont dans `target\release`. Seul `play-league.exe` peut être renommé en `Play League.exe`. Le [guide technique](README.md) détaille les tests Windows et le stockage. Cette version portable est non signée et indépendante de Riot Games.
