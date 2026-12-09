# Architecture QuickSpace

[English](ARCHITECTURE.en.md) · [普通话](ARCHITECTURE.cmn.md) · [हिन्दी](ARCHITECTURE.hi.md) · [Español](ARCHITECTURE.es.md) · [العربية الفصحى](ARCHITECTURE.ar.md) · [Français](ARCHITECTURE.fr.md) · [বাংলা](ARCHITECTURE.bn.md) · [Português](ARCHITECTURE.pt.md) · [Bahasa Indonesia](ARCHITECTURE.id.md) · [اردو](ARCHITECTURE.ur.md) · [Русский](ARCHITECTURE.ru.md) · [Deutsch](ARCHITECTURE.de.md) · [日本語](ARCHITECTURE.ja.md) · [Naijá](ARCHITECTURE.pcm.md) · [مصرى](ARCHITECTURE.arz.md)

[QuickSpace README](../readme/README.fr.md)

Target v1.0 est un lanceur de répertoire local pour Windows 11 x64. Les restrictions de produits et les formats de données sont spécifiés dans [cahier des charges](SPEC.fr.md). Les parties implémentées sont répertoriées en [feuille de route](ROADMAP.fr.md).

## Limites des applications

| Couche | Responsabilité et limites |
|---|---|
| WebView2 et Vite | Vite collecte les ressources HTML, CSS, JS et locales de `src/` à `dist/`. WebView2 affiche l'assembly intégré. Uniquement en mode développement, la fenêtre accède à Vite sur le bouclage. |
| Interface dans Vanilla JS | Mise en page, boîtes de dialogue, filtre, onglet sélectionné, focus, cartes visibles. La recherche fonctionne sur la base de données déjà chargées. JS obtient la version via l'API officielle Tauri. |
| Rust et Tauri 2 | Un processus possède la configuration, la fenêtre native, la barre d'état et l'intégration Windows. Le code de lancement se trouve à `src-tauri/src/main.rs`. Les petits modules sont alloués au fur et à mesure de leur mise en œuvre. |
| Limite IPC | Pour chaque opération, il existe des types explicites d’arguments et de résultats. Rust vérifie les valeurs, les relations et les chemins valides. L'erreur contient du code stable et un message russe clair. Dans la première étape, la fenêtre `main` n'a besoin que de l'autorisation pour lire la version. |

## Flux de données

Une fois lancée, la fenêtre reçoit un instantané de `{config, restored}` à `get_config`. L'indicateur de récupération vous permet d'avertir l'utilisateur. Le module `src/js/library.js` affiche les onglets et filtre cet instantané en mémoire. `src/js/categories.js` appelle `create_category` et `edit_category`, puis demande l'instantané actuel. SortableJS transmet à Rust une liste ordonnée d'UUID. Le magasin vérifie son exhaustivité dans la même transaction, ce qui préserve l'ordre. La suppression d'une catégorie et la suppression des liens vers celle-ci sont également effectuées en une seule transaction.

## Dépôt de schémas v1

Le contenu des onglets système est calculé à partir de `favorite` et `lastOpenedAt`. L'affichage des « Favoris » est réglé sur `settings.showFavorites`, l'affichage des « Récents » et l'historique des enregistrements est réglé sur `settings.showRecent`. Dans le nouveau profil, les deux valeurs sont `false`. A la lecture du schéma v1 précédent, le champ manquant `showFavorites` reçoit la valeur `false`. Après une ouverture réussie dans l'Explorateur, `library.rs` vérifie à nouveau que le chemin correspond au raccourci et enregistre l'heure si l'historique est activé.

`availability.js` à `IntersectionObserver` met en file d'attente les cartes qui tombent dans la zone de défilement. La commande `check_saved_folder` prend un UUID et renvoie le chemin vérifié avec le résultat. La vérification des métadonnées est effectuée une fois le verrou de stockage libéré. Jusqu'à trois contrôles sont exécutés simultanément. Le résultat est réutilisé pendant 30 secondes et mis à jour lors de la prochaine présentation de la carte. Il n'y a pas de minuterie d'interrogation du disque.

`cards.rs` accepte les champs de raccourci modifiables via `save_card`. Des vérifications de répertoire sont effectuées sur le thread de travail avant l'acquisition du verrou de stockage. La comparaison du chemin et l'écriture s'effectuent en une seule transaction. Frontend affiche un avertissement et envoie une confirmation distincte pour le doublon et pour le chemin inaccessible. L'ID, l'ordre et l'heure de création d'une carte existante sont conservés lors de la modification.

`change_cards` accepte les suppressions, les changements de catégorie et les échanges d'UUID. Lors du tri au sein d'une catégorie, Rust réorganise uniquement les positions qu'il occupe dans l'ordre global. Le transfert de répertoire externe vers WebView ouvre le même formulaire que la saisie manuelle et la sélection du système. Le tri au sein de la grille est contrôlé par SortableJS en mode `forceFallback`. [Événements de drag Tauri](https://v2.tauri.app/reference/javascript/api/namespacewebview/#ondragdropevent).

`models.rs` lit l'en-tête `schemaVersion` avant d'analyser les champs, puis vérifie les types, les valeurs et les références. La version 1 est le premier schéma de données publié. Lorsque la version suivante est disponible, la conversion de la v1 est ajoutée au gestionnaire `decode` avec un test pour garantir que les données de la version précédente sont préservées. Actuellement, une version numérique inconnue arrête le chargement et la restauration par-dessus ce fichier.

`config.rs` obtient le répertoire de l'API Tauri Path. Chaque requête lit les données dans un thread de travail. Un mutex d'une seule instance d'application couvre le cycle de lecture, de modification, de vérification et d'écriture. Après validation, Rust écrit la configuration précédente dans une sauvegarde, puis remplace le fichier principal. Pour chaque remplacement, un fichier temporaire est créé dans le même répertoire, `sync_all` est appelé, puis `persist`. L'erreur est renvoyée au code appelant avant que l'opération ne soit validée. Si les deux fichiers sont endommagés, ils sont enregistrés pour une récupération manuelle.

## Intégration du système étape 2

`main.rs` connecte d'abord une instance unique. Lors de la réexécution, les éléments de menu dans `tray.rs` et le gestionnaire de clés dans `shortcuts.rs` accèdent au même contrôleur dans `window.rs`. Il prend en compte l'espace de travail, le DPI et la méthode de placement enregistrée. Pour le mode Near Cursor, le moniteur est déterminé par le pointeur. La combinaison enregistrée est lue à partir de la configuration et le résultat de son enregistrement dans Windows est disponible via `current_shortcut`.

En `folders.rs`, la commande `pick_card_path` renvoie le répertoire ou le chemin EXE sélectionné dans la boîte de dialogue système sous forme de carte. Lors de l'ouverture d'une carte enregistrée, `open_saved_folder` obtient son chemin depuis le stockage par UUID. Le module `targets.rs` vérifie le type de cible dans le thread de travail. Le répertoire est ouvert avec l'action Windows `explore`, le lien HTTP/HTTPS avec l'action `open`, le programme local avec `Command::new` avec le chemin complet vers l'EXE et aucun argument. La disponibilité du site n'est pas vérifiée par une requête réseau. La boîte de dialogue système et l'éditeur de catégories s'arrêtent pour masquer la fenêtre lorsque le focus est perdu. Lorsque la fenêtre est affichée, l'événement `launcher-shown` redonne le focus à la recherche. Les modifications de hauteur du contenu sont transmises de `ResizeObserver` à `window.rs`, où la taille est limitée à la zone active du moniteur.

## Des solutions pour les prochaines étapes

- **Paramètres et modifications du système.** `settings.rs` sérialise les modifications de paramètres ainsi que l'enregistrement de la combinaison et la bascule d'exécution automatique. Si une sauvegarde échoue, elle restaure les valeurs système précédentes. `autostart.rs` règle `auto-launch` sur le mode `CurrentUser`. L’entrée Exécuter appartient à l’utilisateur actuel, même dans un processus élevé. Lors de la lecture, l'arrêt via le gestionnaire de tâches est pris en compte. Le programme de désinstallation NSIS supprime l'entrée de la même partition HKCU.
- **Échange de configuration.** `data.rs` accepte l'opération et le chemin est sélectionné dans la boîte de dialogue système. Avant de confirmer l'importation, Rust valide le fichier et enregistre l'état actuel sur une copie de sauvegarde. Avant le remplacement, l'état sous la serrure est revérifié. Le dernier paramètre de tabulation accepte l'UUID de la catégorie d'utilisateur, la touche de tabulation calculée ou `null`.
- **Window.** Le processus résident sépare l'affichage, le masquage et la sortie explicite. La position est calculée dans la zone de travail du moniteur actif, en tenant compte du DPI. Lorsqu'il est affiché, le focus revient à la recherche. Lorsque la boîte de dialogue ou l'édition est ouverte, le masquage dû à une perte de concentration est bloqué. On voit le premier lancement, l'exécution automatique cachée est appliquée en fonction des paramètres.
- **Storage.** Rust gets the data directory via the Tauri Path API. `config.json` contient `schemaVersion`, des paramètres, des catégories et des cartes avec un UUID et un ordre stables. Les cartes sans catégorie ont `categoryId: null`. Tous, Favoris et Récents sont des vues calculées. L'historique d'ouverture est dérivé de `lastOpenedAt` après une ouverture réussie.
- **Intégrité.** Les modifications passent par un seul propriétaire d'enregistrement. L'état validé est enregistré dans un fichier temporaire à côté du fichier principal, puis le fichier cible est remplacé en tenant compte de la sémantique de remplacement sous Windows. Le dernier `config.backup.json` valide est stocké. Les octets endommagés sont stockés séparément avant d'être restaurés. Une future version du schéma doit bloquer explicitement les écritures. Les importations sont vérifiées et une copie est préparée avant que le remplacement ne soit confirmé.
- **Vitesse.** Vérifiez la disponibilité sur demande, limitez le nombre de contrôles simultanés, supprimez les résultats obsolètes. Le glisser-déposer des éléments via SortableJS utilise l'ordre interne des cartes. Les dossiers externes proviennent de l'événement Tauri. Les deux chemins d’entrée sont vérifiés ensemble sous Windows.
- **Ressources et distribution.** Lucide est inclus dans la version locale avec des icônes séparées. La police système est Segoe UI. Le package cible est NSIS EXE x64, l'utilisateur final a besoin de WebView2. La v1.0 manque de la partie serveur, des pages externes, de la télémétrie et des mises à jour automatiques.

La recherche utilise des chaînes de titre, de chemin et de catégorie préparées. La carte conserve son nœud DOM entre les requêtes. Lorsque la configuration change, l'interface met à jour l'index et réinitialise le cache des nœuds.

Le programme d'installation NSIS pour l'utilisateur actuel inclut le package WebView2 autonome. Au démarrage, `runtime.rs` vérifie d'abord la détection par défaut de WebView2. Si le chargeur de démarrage ne trouve pas d'environnement installé et que le chemin d'accès n'est pas explicitement spécifié, QuickSpace vérifie le répertoire système Microsoft EdgeWebView dans Program Files (x86) et spécifie la version la plus récente trouvée pour son processus. [Options du chargeur WebView2](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/webview2-idl).

Matériel de référence pour le développement. [Configuration de Vite](https://v2.tauri.app/start/frontend/vite/) · [Capabilities](https://v2.tauri.app/security/capabilities/) · [Configuration requise pour Windows](https://v2.tauri.app/start/prerequisites/).

## 1.2.0 · 2026-12-09

Rust et l’interface partagent un catalogue local de traductions. La langue choisie est enregistrée dans `settings.language`.
