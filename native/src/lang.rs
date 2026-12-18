//! French display text for messages and League labels. Keep stored values in
//! their original form so changing language never rewrites account data.

pub fn translate(s: &str) -> String {
    if let Some(error) = s.strip_suffix(" The saved key is unchanged.") {
        return format!("{} La clé enregistrée reste inchangée.", message(error));
    }
    message(s)
}

fn message(s: &str) -> String {
    match s {
        "Choose a sign-in timeout between 10 and 60 seconds." => "Choisissez un délai de connexion entre 10 et 60 secondes.",
        "The account switch expired. Select the profile again." => "Le délai de changement de compte a expiré. Sélectionnez à nouveau le profil.",
        // Account management
        "Choose account · League Desk" => "Choisir un compte · League Desk",
        "Live companion · League Desk" => "Suivi en direct · League Desk",
        "Saved to your Windows vault." => "Enregistré dans votre coffre-fort Windows.",
        "Account removed from this device." => "Compte supprimé de cet appareil.",
        "Enter a polling interval between 15 and 300 seconds." => "Choisissez un intervalle de 15 à 300 secondes.",
        "Settings saved." => "Paramètres enregistrés.",
        "Imported. The original database is unchanged." => "Importation terminée. La base d’origine reste intacte.",
        "Enter a game name and tag in separate fields." => "Saisissez le pseudo et le tag dans deux champs distincts.",
        "Select a supported region." => "Sélectionnez une région prise en charge.",
        "That Riot ID is already saved in this region." => "Cet ID Riot est déjà enregistré dans cette région.",
        "Enter the login username and password or switch off autofill." => "Saisissez votre nom d’utilisateur et votre mot de passe ou désactivez la saisie automatique.",

        // Launcher, session selection and sign-in
        "Riot Client was not detected in the foreground. Check the configured installation." => "Client Riot non détecté au premier plan. Vérifiez le chemin de l’installation.",
        "Riot Client detected. Windows cannot access the sign-in fields." => "Client Riot détecté. Windows ne voit pas les champs de connexion.",
        "Riot Client detected. The sign-in fields do not support filling. Enter them manually." => "Client Riot détecté. Ces champs nécessitent une saisie manuelle.",
        "Riot form recognized. Windows reports two writable fields. Nothing was entered." => "Formulaire Riot reconnu. Windows signale deux champs modifiables. Aucune saisie effectuée.",
        "Could not locate the Windows desktop." => "Impossible de localiser le Bureau Windows.",
        "Could not locate League Desk." => "Impossible de localiser League Desk.",
        "A file named League Desk - Play.lnk already exists on your desktop." => "Un fichier nommé League Desk - Play.lnk existe déjà sur votre Bureau.",
        "Could not create the desktop shortcut." => "Impossible de créer le raccourci sur le Bureau.",
        "Desktop shortcut created." => "Raccourci créé sur le Bureau.",
        "Sign-in timed out. Check that the Riot sign-in form is visible and try again." => "Délai de connexion dépassé. Vérifiez que le formulaire de connexion Riot est visible et réessayez.",
        "Switch cancelled. League is still open." => "Changement de compte annulé. League est toujours ouvert.",
        "Sign-in cancelled." => "Connexion annulée.",
        "Keep Play League.exe in the same folder as league-desk.exe." => "Placez Play League.exe dans le même dossier que league-desk.exe.",
        "Quick launch enabled. Check the active Riot ID before playing." => "Lancement rapide activé. Vérifiez l’ID Riot actif avant de jouer.",
        "Quick launch disabled." => "Lancement rapide désactivé.",
        "League is running. Open Riot Client from the taskbar or tray, then check the signed-in account." => "League est ouvert. Ouvrez le client Riot depuis la barre des tâches ou la zone de notification et vérifiez le compte connecté.",
        "League is already open. Sign out in Riot Client, then select the profile again." => "League est déjà ouvert. Déconnectez-vous du client Riot, puis sélectionnez à nouveau ce profil.",
        "Check the Riot ID before clicking Play. If the session expired, sign in again and complete any verification." => "Vérifiez l’ID Riot avant de cliquer sur Jouer. Si la session a expiré, reconnectez-vous et effectuez les vérifications demandées.",
        "Check the Riot ID. If it differs, sign out in Riot Client and sign in to this account. You can scan the QR code with Riot Mobile and confirm on your phone." => "Vérifiez l’ID Riot. Si le compte affiché est différent, déconnectez-vous du client Riot, puis connectez-vous au compte choisi. Vous pouvez scanner le code QR avec Riot Mobile et confirmer sur votre téléphone.",
        "Check the Riot ID in Riot Client. Sign in if needed and complete any verification. On a trusted PC, choose Stay Signed In to reuse this session." => "Vérifiez l’ID Riot dans le client Riot. Connectez-vous si nécessaire et effectuez les vérifications demandées. Sur un PC de confiance, cochez « Rester connecté » pour réutiliser cette session.",
        "Riot Client was not found. Set the path to RiotClientServices.exe in Settings." => "Client Riot introuvable. Indiquez le chemin de RiotClientServices.exe dans les Paramètres.",
        "Choose the full path to RiotClientServices.exe in Settings." => "Indiquez le chemin complet de RiotClientServices.exe dans les Paramètres.",
        "Could not open your browser. Go to https://developer.riotgames.com/" => "Impossible d’ouvrir le navigateur. Rendez-vous sur https://developer.riotgames.com/",
        "Autofill stopped. Check the sign-in form in Riot Client." => "Saisie automatique interrompue. Vérifiez le formulaire de connexion du client Riot.",
        "No compatible Riot sign-in form found. If signed in, sign out in Riot Client first." => "Aucun formulaire de connexion compatible détecté. Si vous êtes connecté au client Riot, déconnectez-vous d’abord.",
        "Fields filled. Confirm sign-in in Riot Client." => "Champs remplis. Confirmez la connexion dans le client Riot.",
        "Sign-in requested once. Complete any verification in Riot Client." => "Une demande de connexion a été envoyée. Effectuez les vérifications demandées dans le client Riot.",
        "Save the login username and password first." => "Enregistrez d’abord votre nom d’utilisateur et votre mot de passe.",
        "Configure Riot Client in Settings." => "Configurez le client Riot dans les Paramètres.",
        "Autofill timed out. Use Riot Client to finish signing in." => "Délai de saisie automatique dépassé. Terminez la connexion dans le client Riot.",
        "Autofill cancelled." => "Saisie automatique annulée.",
        "Cannot verify Riot Client. Fill the fields manually." => "Impossible de vérifier le client Riot. Remplissez les champs manuellement.",
        "Riot publisher verification failed. Autofill stopped." => "Impossible de confirmer que Riot est l’éditeur. Saisie automatique interrompue.",

        // Clipboard
        "Copied. Clipboard clears in 30 seconds." => "Copié. Le presse-papiers sera vidé dans 30 secondes.",
        "Clipboard is busy. Please try again." => "Presse-papiers occupé. Réessayez.",
        "Windows could not copy the selected field." => "Windows n’a pas pu copier le champ sélectionné.",
        "Select a nonempty field without null characters." => "Choisissez un champ non vide sans caractère nul.",
        "Bring League Desk to the front before copying." => "Placez League Desk au premier plan avant de copier.",
        "Windows could not exclude this item from clipboard history." => "Windows n’a pas pu exclure cet élément de l’historique du presse-papiers.",
        "Windows could not prepare the clipboard." => "Windows n’a pas pu préparer le presse-papiers.",
        "Windows could not track this clipboard item." => "Windows n’a pas pu suivre cet élément du presse-papiers.",
        "Windows could not start the clipboard timer." => "Windows n’a pas pu programmer l’effacement du presse-papiers.",

        // Key management and API
        "Enter a key or open the developer portal." => "Saisissez une clé ou ouvrez le portail développeur.",
        "Checking the replacement with Riot…" => "Vérification de la nouvelle clé auprès de Riot…",
        "Riot denied API access. Sync paused. Check key permissions or replace the key in Settings." => "Riot a refusé l’accès à l’API. Synchronisation suspendue. Vérifiez les autorisations de la clé ou remplacez-la dans les Paramètres.",
        "Riot accepted the key. Save settings to activate it." => "Riot a validé la clé. Enregistrez les paramètres pour l’activer.",
        "Riot accepted the saved key. Sync is enabled." => "Riot a validé la clé enregistrée. Synchronisation activée.",
        "The saved key is unchanged." => "La clé enregistrée reste inchangée.",
        "Key removed. Sync paused." => "Clé supprimée. Synchronisation suspendue.",
        "Copy a Riot API key from the developer portal first." => "Copiez d’abord une clé API Riot depuis le portail développeur.",
        "Add a Riot API key in Settings to sync." => "Ajoutez une clé API Riot dans les Paramètres pour synchroniser vos données.",
        "Sync queued. Validate or replace the key in Settings." => "Synchronisation en attente. Validez ou remplacez la clé dans les Paramètres.",
        "Riot denied access. Check your API key, expiration and permissions." => "Riot a refusé l’accès. Vérifiez votre clé API, sa date d’expiration et ses autorisations.",
        "Choose a supported League region." => "Choisissez une région de League prise en charge.",
        "Unable to initialize the network client." => "Impossible d’initialiser le client réseau.",
        "Add a Riot API key in Settings first." => "Ajoutez d’abord une clé API Riot dans les Paramètres.",
        "Invalid Riot API key format." => "Format de clé API Riot incorrect.",
        "Rate limiter unavailable." => "Le service de limitation des requêtes est indisponible.",
        "Could not reach Riot. Check your connection and try again." => "Impossible de joindre Riot. Vérifiez votre connexion et réessayez.",
        "Riot returned data in an unexpected format." => "Le format des données envoyées par Riot est inattendu.",
        "Rank unavailable. Verify the account region." => "Rang indisponible. Vérifiez la région du compte.",
        "Unable to validate this key for the selected region." => "Impossible de valider cette clé pour la région sélectionnée.",
        "Riot ID not found. Check name and tag." => "ID Riot introuvable. Vérifiez le pseudo et le tag.",
        "No League profile was found on the selected server." => "Aucun profil League trouvé sur le serveur sélectionné.",
        "Match history unavailable." => "Historique des parties indisponible.",
        "Riot did not identify this player in the live game." => "Riot n’a pas identifié ce joueur dans la partie en cours.",
        "Sync this account to enable live tracking." => "Synchronisez ce compte pour activer le suivi en direct.",

        // Queues, activity and rank labels
        "Normal Draft" => "Normale (Draft)",
        "Ranked Solo/Duo" => "Classée Solo/Duo",
        "Normal Blind" => "Normale (aveugle)",
        "Ranked Flex" => "Classée Flex",
        "Swiftplay" => "File Rapide",
        "Custom" => "Personnalisée",
        "Quickplay" => "Partie rapide",
        "Co-op vs AI" => "Coop vs IA",
        "Tutorial" => "Tutoriel",
        "One for All" => "Un pour tous",
        "Bot" => "IA",
        "Flash" => "Saut éclair",
        "Smite" => "Châtiment",
        "Exhaust" => "Fatigue",
        "Ghost" => "Fantôme",
        "Heal" => "Soins",
        "Barrier" => "Barrière",
        "Ignite" => "Embrasement",
        "Cleanse" => "Purge",
        "Teleport" => "Téléportation",
        "Mark" => "Marquage",
        "Arena" => "Arène",
        "Unknown" => "Inconnu",
        "Hidden player" => "Joueur masqué",
        "Not synced" => "Non synchronisé",
        "Unranked" | "UNRANKED" => "Non classé",

        // Vault
        "This vault needs another version of LeagueDesk." => "Ce coffre-fort nécessite une autre version de League Desk.",
        "The vault contains an unreadable record. No changes were made." => "Une entrée du coffre-fort est illisible. Aucune modification effectuée.",
        "Could not encode the vault." => "Impossible d’encoder les données du coffre-fort.",
        "Vault revision limit reached." => "Nombre maximal de versions du coffre-fort atteint.",
        "The vault changed in another window. Reopen LeagueDesk before editing." => "Le coffre-fort a été modifié dans une autre fenêtre. Rouvrez League Desk avant toute modification.",
        "Cannot open the old LoL Account Manager database for reading." => "Impossible d’ouvrir l’ancienne base de données de LoL Account Manager en lecture.",
        "Could not read the LoL Account Manager database. Check its format and try again." => "Impossible de lire la base de données de LoL Account Manager. Vérifiez son format et réessayez.",
        "Vault size limit reached." => "Taille maximale du coffre-fort atteinte.",
        "Windows could not encrypt your changes. Nothing was saved." => "Windows n’a pas pu chiffrer vos modifications. Aucune donnée enregistrée.",
        "Cannot unlock the vault. Use the original Windows account and device." => "Impossible de déverrouiller le coffre-fort. Utilisez le compte Windows et l’appareil d’origine.",
        "LeagueDesk needs Windows to protect your accounts." => "League Desk a besoin de Windows pour protéger vos comptes.",

        // Windows notification area
        "The notification area worker stopped unexpectedly." => "Le service de la zone de notification s’est arrêté de manière inattendue.",
        "Windows could not add League Desk to the notification area." => "Windows n’a pas pu ajouter League Desk à la zone de notification.",
        "League Desk is already running but could not be reached." => "League Desk est déjà ouvert, mais ne répond pas.",
        _ => return dynamic(s).unwrap_or_else(|| s.to_owned()),
    }.to_owned()
}

fn dynamic(s: &str) -> Option<String> {
    // Keep diagnostic details intact, especially native Windows error codes and paths.
    for (prefix, translated) in [
        (
            "Could not launch Riot Client. ",
            "Impossible de lancer le client Riot.",
        ),
        (
            "Unable to access the local vault. ",
            "Impossible d’accéder au coffre-fort local.",
        ),
        (
            "Cannot create vault folder. ",
            "Impossible de créer le dossier du coffre-fort.",
        ),
        (
            "Could not start the notification area worker. ",
            "Impossible de démarrer le service de la zone de notification.",
        ),
        (
            "Could not check for another instance. ",
            "Impossible de vérifier si League Desk est déjà ouvert.",
        ),
        (
            "Could not register the tray window. ",
            "Impossible d’enregistrer la fenêtre de la zone de notification.",
        ),
        (
            "Could not create the tray window. ",
            "Impossible de créer la fenêtre de la zone de notification.",
        ),
    ] {
        if let Some(detail) = s.strip_prefix(prefix) {
            return Some(format!("{translated} {detail}"));
        }
    }
    if let Some(name) = s.strip_suffix(" synced.") {
        return Some(format!("Compte synchronisé · {name}"));
    }
    if let Some(name) = s
        .strip_prefix("Windows did not provide ")
        .and_then(|v| v.strip_suffix('.'))
    {
        return Some(format!("Windows n’a pas fourni la variable {name}."));
    }
    if let Some(seconds) = s
        .strip_prefix("Riot request limit reached. Retry in ")
        .and_then(|v| v.strip_suffix(" s."))
    {
        return Some(format!(
            "Limite de requêtes Riot atteinte. Réessayez dans {seconds} s."
        ));
    }
    if let Some(code) = s
        .strip_prefix("Riot service returned HTTP ")
        .and_then(|v| v.strip_suffix(". Try again later."))
    {
        return Some(format!(
            "Le service Riot a renvoyé le code HTTP {code}. Réessayez plus tard."
        ));
    }
    if let Some(id) = s
        .strip_prefix("Queue ")
        .filter(|id| id.parse::<i32>().is_ok())
    {
        return Some(format!("File {id}"));
    }
    if let Some((champion, queue)) = s.split_once("   /   ") {
        return Some(format!("{champion}   /   {}", message(queue)));
    }
    rank(s)
}

fn rank(s: &str) -> Option<String> {
    let (label, points) = match s.split_once('·') {
        Some((label, points)) => {
            let lp = points.trim().strip_suffix(" LP")?.parse::<i32>().ok()?;
            (label.trim_end(), Some(lp))
        }
        None => (s, None),
    };
    let (tier, division) = label.split_once(' ').unwrap_or((label, ""));
    if !matches!(division, "" | "I" | "II" | "III" | "IV" | "V") {
        return None;
    }
    let mut result = match tier.to_ascii_lowercase().as_str() {
        "iron" => "Fer",
        "bronze" => "Bronze",
        "silver" => "Argent",
        "gold" => "Or",
        "platinum" => "Platine",
        "emerald" => "Émeraude",
        "diamond" => "Diamant",
        "master" => "Maître",
        "grandmaster" => "Grand Maître",
        "challenger" => "Challenger",
        "unranked" => "Non classé",
        _ => return None,
    }
    .to_owned();
    if !division.is_empty() {
        result.push(' ');
        result.push_str(division);
    }
    if let Some(lp) = points {
        result.push_str(&format!("   ·   {lp} PL"));
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::translate;

    #[test]
    fn messages_keep_the_player_name_and_windows_error() {
        assert_eq!(translate("Gold synced."), "Compte synchronisé · Gold");
        assert_eq!(
            translate("Windows did not provide LOCALAPPDATA."),
            "Windows n’a pas fourni la variable LOCALAPPDATA."
        );
        assert_eq!(
            translate("Could not launch Riot Client. OS error 5"),
            "Impossible de lancer le client Riot. OS error 5"
        );
        assert_eq!(
            translate("Desktop shortcut created."),
            "Raccourci créé sur le Bureau."
        );
        assert_eq!(translate("Sign-in cancelled."), "Connexion annulée.");
    }

    #[test]
    fn key_replacement_translates_both_clauses() {
        assert_eq!(translate("Riot request limit reached. Retry in 135 s. The saved key is unchanged."),
            "Limite de requêtes Riot atteinte. Réessayez dans 135 s. La clé enregistrée reste inchangée.");
        assert_eq!(
            translate("Riot service returned HTTP 503. Try again later."),
            "Le service Riot a renvoyé le code HTTP 503. Réessayez plus tard."
        );
    }

    #[test]
    fn league_terms_and_fallbacks() {
        for (en, fr) in [
            ("Grandmaster", "Grand Maître"),
            ("Silver IV", "Argent IV"),
            ("Emerald I   ·   43 LP", "Émeraude I   ·   43 PL"),
            ("Unranked", "Non classé"),
            ("Ranked Flex", "Classée Flex"),
            ("Queue 321", "File 321"),
            ("Sona   /   Arena", "Sona   /   Arène"),
            ("Gold Rush", "Gold Rush"),
            ("K’Santé", "K’Santé"),
            ("My ID#123", "My ID#123"),
            ("ARAM", "ARAM"),
            ("", ""),
        ] {
            assert_eq!(translate(en), fr);
        }
    }
}
