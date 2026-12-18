# League Desk · Feuille de route 0.8.x et 0.9.x

**18 décembre 2026** · La série 0.8.1 à 0.8.5 est validée, avec une branche, une PR et une fusion par version. La série 0.9.x reste à confirmer.

## 0.8.x · Faciliter les tâches quotidiennes

| Version | Ce que tu pourras faire | Critère de validation |
| --- | --- | --- |
| 0.8.1 · Fiabilité | Vérifier le formulaire Riot sans saisie, repérer et relancer les échecs, suivre un résultat en attente, contrôler la clé et consulter un bilan local | Sur 18 profils dont deux en échec, seules deux tâches repartent. Une coupure avant la fin d’une partie n’empêche plus la vérification. Vérifier séparément le formulaire réel |
| 0.8.2 · Choix du compte | Dans le sélecteur, saisir un champion, choisir une période et un minimum de parties, puis comparer taux, KDA et dernière partie avant de choisir | Avec un minimum de dix parties, un compte à 1/1 reste visible hors classement et un compte à 30/50 devient premier. Entrée conserve le choix explicite, les favoris et le mode de connexion |
| 0.8.3 · File à la carte | Filtrer les profils en échec ou jamais synchronisés, sélectionner un sous-ensemble, suspendre les prochains départs et reprendre la file. Afficher l’ancienneté des données | Une sélection de trois profils lance trois tâches uniques. La pause laisse finir la tâche active. Une reprise respecte toujours le délai Riot et une clé refusée |
| 0.8.4 · Bilan de session | Consulter les parties jouées aujourd’hui ou sur une semaine, le temps de jeu, les séries et les écarts de PL observés. Ouvrir un jour du calendrier pour voir ses parties | Une partie apparaît une fois par profil. Les résultats sans date sont signalés à part. Deux relevés espacés donnent une variation nette, sans inventer un gain par partie |
| 0.8.5 · Confidentialité | Activer un mode streamer avec pseudonymes locaux dans les cartes, le sélecteur, le scout, les messages et la zone de notification. Masquer les champs de connexion et désactiver les copies en mode privé | Aucun marqueur fictif ne doit apparaître en FR ou EN, y compris dans les erreurs et infobulles. Le mode ne masque que League Desk, les fenêtres Riot restent indépendantes |

**Ordre recommandé.** Commencer par le sélecteur par champion. Il réutilise les statistiques locales et répond directement au choix parmi 18 profils. Définir les règles de masquage avant d’ajouter des notes privées en 0.9.1. Si le besoin principal reste le changement de PC, avancer la conception de la 0.9.0 dès la validation de la 0.8.1.

## 0.9.x · Changer de PC et organiser les profils

### 0.9.0 · Export et restauration portables

1. **Définir les données transférables.** Créer un format versionné avec une liste explicite de profils de jeu, rangs, objectifs, résultats et préférences compatibles. Exclure les noms de connexion, mots de passe, clés Riot, jetons, chemins, actions de connexion, choix de session et données temporaires du scout. Ne jamais sérialiser le coffre complet dans le fichier portable.
2. **Protéger l’export.** Faire revoir le format avant de l’implémenter. Utiliser une bibliothèque maintenue, une dérivation de clé adaptée à une phrase secrète et un chiffrement authentifié. Prévenir qu’une phrase perdue rend l’archive inutilisable. Borner la taille et la consommation de ressources avant déchiffrement.
3. **Prévisualiser.** Ouvrir le fichier sans modifier le coffre. Afficher ajouts, doublons, conflits de région ou d’identité et données ignorées. Proposer de passer les cas ambigus. Ne jamais rapprocher deux comptes sur leur seul libellé.
4. **Restaurer.** Après confirmation, sauvegarder le coffre local, contrôler sa révision, fusionner les résultats par compte et identifiant, puis enregistrer en une transaction sous DPAPI sur le PC de destination. Conserver les secrets déjà présents sur place. Laisser les automatismes désactivés pour les nouveaux profils.
5. **Valider sur deux environnements Windows.** Importer 18 profils et 2 160 résultats, rouvrir, réimporter et vérifier zéro doublon. Essayer mauvaise phrase, fichier tronqué, version inconnue, manque d’espace et modification simultanée. Le coffre doit rester intact en cas d’échec. Documenter une restauration de sauvegarde éprouvée.

**Point de décision avant développement** — Préciser le traitement des préférences en conflit et des profils sans identité stable. La copie du fichier SQLite protégé par DPAPI ne constitue pas un transfert portable pris en charge.

### Versions suivantes

| Étape | Fonctionnalités et dépendances | Validation proposée |
| --- | --- | --- |
| 0.9.1 · Organisation | Groupes, étiquettes, filtres et notes privées locales. Étendre le format portable avec une option explicite pour les notes, exclues par défaut | Supprimer un groupe conserve ses profils. Le mode streamer masque notes et étiquettes. Une archive 0.9.0 reste lisible |
| 0.9.2 · Comparaison | Deux comptes côte à côte, champion, volume, KDA, durée et rang sur la même période et le même mode. Réutiliser les seuils de la 0.8.2 | Un profil sans historique reste comparable avec des valeurs manquantes explicites. La maîtrise toutes saisons reste distincte |
| 0.9.3 · Bilans périodiques | Étendre le bilan de session en rapports hebdomadaires et mensuels locaux, avec objectifs et export de statistiques anonymisées à la demande | Changement de mois, fuseau local, données manquantes et profil supprimé testés. Aucun envoi automatique |

## Règles communes

- Interface et guides FR/EN, français initial. Profils fictifs pour les captures. Tester à 930 × 550 et 1120 × 740, au clavier et hors ligne.
- Préserver les données cumulées, le poids égal des profils classés, les limites Riot et la séparation des identités. Aucun calcul de MMR caché ou recherche des joueurs masqués.
- À chaque lot, vérifier les migrations, le coût CPU/mémoire, la confidentialité et les deux exécutables Windows. Séparer les essais simulés de la validation avec Riot.
- La publication de la série 0.8.x est autorisée. Le [workflow Windows](../.github/workflows/release.yml) se déclenche sur les notes de version fusionnées dans `main`.
