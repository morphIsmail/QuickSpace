# Vérification de QuickSpace

[English](TESTING.en.md) · [普通话](TESTING.cmn.md) · [हिन्दी](TESTING.hi.md) · [Español](TESTING.es.md) · [العربية الفصحى](TESTING.ar.md) · [Français](TESTING.fr.md) · [বাংলা](TESTING.bn.md) · [Português](TESTING.pt.md) · [Bahasa Indonesia](TESTING.id.md) · [اردو](TESTING.ur.md) · [Русский](TESTING.ru.md) · [Deutsch](TESTING.de.md) · [日本語](TESTING.ja.md) · [Naijá](TESTING.pcm.md) · [مصرى](TESTING.arz.md)

[QuickSpace README](../readme/README.fr.md)

### Version 1.1.2 - icônes et couleurs

Dans WebView2 natif, nous avons vérifié que les 20 icônes SVG étaient visibles à l'ouverture du formulaire, qu'il n'y avait pas de sélection de couleur système, que les 24 échantillons correspondaient sur les deux formulaires et que l'aperçu était mis à jour. Des cartes de dossiers, de sites et de catégories ont été créées. Après le redémarrage, la lecture des icônes et couleurs sélectionnées a été vérifiée. Lorsque vous renommez une carte et une catégorie avec les mêmes couleurs personnalisées, les deux couleurs sont conservées. A réussi les 19 tests Rust.
### Version 1.1.0 - programmes et sites

Dans WebView2 sous Windows, le bouton « Ajouter un raccourci » a ouvert le formulaire et « Sélectionner EXE... » a ouvert la boîte de dialogue de sélection de fichier système. Un programme de test avec un espace et du cyrillique dans le nom en a été sélectionné. En cliquant sur la carte enregistrée, le programme a été lancé, ce qui a été confirmé par le fichier de contrôle créé. Dans la deuxième carte, l'adresse HTTP a été saisie manuellement. Après le clic, le serveur de test a reçu une requête du navigateur avec le cas de chemin et les paramètres attendus. Réalisation de 19 tests Rust, notamment vérification des formats cibles et lecture d'anciennes cartes.
## Étape 1 - procédure de vérification sous Windows

1. Dans un répertoire de travail propre avec des sources, exécutez `npm.cmd ci`. Cochez `node -v`, `cargo -V`, `rustc -Vv` et `npm.cmd run tauri -- info`. L'architecture cible est x86_64 MSVC.
2. Exécutez `npm.cmd run build`. Vérifiez `dist/index.html` et JS/CSS local. Le lancement `npm.cmd run dev` doit avoir la même adresse que `build.devUrl`.
3. Exécutez `npm.cmd run tauri -- dev`. Attendez la fenêtre QuickSpace, lisez le message « Vos dossiers favoris sont toujours à portée de main » et la version 1.0.0. Le mappage de version vérifie l'appel depuis JS via IPC autorisé. Fermez la fenêtre et attendez que le Vite s'arrête. (RU: «Ваши любимые папки всегда под рукой»)
4. Exécutez `npm.cmd run tauri -- build --no-bundle`. Exécutez `src-tauri/target/release/quickspace.exe` lorsque le serveur de développement est arrêté. Vérifiez le même texte, icône, version et fermeture normale du processus.
5. Vérifiez si [`SPEC.md`](../../translations/SPEC.fr.md) et [`docs/SPEC.md`](SPEC.fr.md) correspondent à l'aide de SHA-256. Enregistrez les versions, les observations et les erreurs dans le journal ci-dessous.

## Matrice pour les prochaines étapes

| Étapes | Chèques |
|---|---|
| 2, 7 | Premier lancement répété, une instance, affichage et masquage de la barre d'état et utilisation de la clé globale, gestion d'un conflit, ouverture de l'Explorateur, perte de focus, utilisation des boîtes de dialogue modales, sortie explicite. |
| 3 | Tests automatiques Rust pour les modèles, la validation, les migrations, les versions inconnues, les première et deuxième lectures, les écritures concurrentes, les échecs d'écriture, la récupération à partir d'une copie et l'enregistrement d'un original corrompu. Enregistrez les répertoires temporaires. |
| 4, 5 | CRUD des catégories et des fiches, dissociation des catégories, commande au redémarrage, glisser-déposer interne depuis l'explorateur, recherche de champs et restauration des onglets. Autotests des opérations de base avec les cartes. Sélection du dossier système, chemin manuel, duplication, annulation, erreur d'accès. La suppression d'un raccourci préserve le contenu du répertoire de test. |
| 5, 6 | Dossiers locaux avec espaces et cyrillique, disque externe, dossier UNC inaccessible, réactivité lorsque l'appareil est déconnecté. Favoris, trois types de cartes, historique jusqu'à 10 entrées, effacement et désactivation de l'historique. Flèches, Entrée, Échap, Tabulation et combinaisons §13 à l'intérieur et à l'extérieur des champs de saisie. |
| 7 | Thèmes, opacité et lisibilité, sauvegarde des paramètres après redémarrage, exécution automatique avec consentement, réinitialisation. Importez et exportez via les boîtes de dialogue système, sauvegarde, annulation et fichier invalide. |
| 8 | Windows 11 x64 sans Node/Rust, installation et désinstallation de NSIS, exécution hors ligne, plusieurs moniteurs, échelles à 100 %, 125 %, 150 % et 200 %. Avec 500 cartes, mesurez l'apparence d'une fenêtre déjà en cours d'exécution (cible ≤ 200 ms), la recherche (cible ≤ 50 ms), le changement d'onglet, la charge en arrière-plan et la mémoire. |

## Journal des tests

### Version 1.1.3 - déplacement des onglets de catégories

Dans une fenêtre Windows native, des collections comportant 1, 6 et 60 catégories ont été testées avec des largeurs de 360 ​​et 720 pixels logiques. Dans un test comportant 60 catégories, les onglets occupaient respectivement 31 et 14 lignes. Il n’y a pas eu de débordement horizontal, y compris le titre long sans espaces. Dans les six cas, cliquer sur le dernier onglet a filtré les cartes, laissant la rangée inférieure de la fenêtre visible. A réussi les 19 tests Rust.

### Version 1.1.1 - menus contextuels

Dans une fenêtre native de Windows, un clic droit sur l'arrière-plan de l'en-tête n'a pas ouvert le menu. Un clic droit sur la carte a ouvert son menu, à partir duquel le formulaire d'édition a été appelé avec succès. Dans le champ de recherche, les commandes « Copier » et « Coller » ont été vérifiées via le menu standard WebView2 avec lecture du presse-papiers et de la valeur finale du champ. « Enregistrer sous » et « Imprimer » manquaient dans le menu. La saisie vocale était affichée dans le sous-élément «Autres outils». Les 19 tests Rust ont réussi.

### Version 1.0.2 - visibilité des onglets système

Dans un profil Windows distinct, les deux cases sont décochées lors du premier lancement. Dans la section « Données », les quatre combinaisons de paramètres sont vérifiées. Lorsque vous masquez l'onglet Favoris actif, l'onglet Tous est sélectionné. Après un redémarrage, le choix de l'utilisateur était rétabli. L'ancienne configuration sans le champ `showFavorites` chargé avec les Favoris masqués et la valeur `showRecent` enregistrée. A réussi les 18 tests Rust.

### Version 1.0.1 - panneau supérieur

Dans une fenêtre native de Windows avec un profil séparé, l'ordre des boutons de la barre supérieure a été vérifié : ajouter un dossier, une catégorie, des paramètres, masquer. Une tentative d'appel de la commande supprimée `choose_and_open_folder` via IPC a été rejetée. Une fiche de catalogue temporaire a été créée à l'aide du formulaire. En cliquant sur la carte, vous avez ouvert ce répertoire exact dans l'Explorateur et mis à jour l'historique. Les 18 tests Rust ont réussi.

### 7 et 8 décembre 2026 – Étape 8

La version a été construite à l'aide de la commande `npm.cmd run tauri -- build --bundles nsis` sur MSVC x64. J'ai réussi la version Vite, `cargo fmt` et 18 tests Rust avec `--locked --offline`. Un nouveau test de régression vérifie la lecture de la branche d'exécution automatique manquante dans un profil Windows propre.

| Vérifier | Résultat mesuré |
|---|---|
| Touche de raccourci pour 500 cartes | 15 affichages d'une fenêtre déjà en cours d'exécution. De la pression à `IsWindowVisible` médiane 13,1 ms, maximum 28,4 ms avec un objectif de 200 ms. |
| Rechercher dans WebView2 | 500 fiches, 10 catégories, 30 requêtes avec 0, 1, 50 ou 500 résultats. De l'événement d'entrée au calcul du layout, maximum 18,2 ms. Jusqu'à la trame suivante, médiane 10,0 ms, 95e centile 24,3 ms, maximum 24,8 ms avec un objectif de 50 ms. Il s'agit du temps jusqu'à la trame de rappel, sans mesurer la sortie de pixels du moniteur. Avant la mise en cache des nœuds et des chaînes de recherche, un seul échantillon atteignait 154,5 ms. |
| Changement d’onglet et consommation au repos | 12 commutateurs avec recalcul de disposition, médiane 11,1 ms et maximum 14,1 ms. Après masquage, les sept processus QuickSpace et WebView2 combinés utilisaient 285,5 Mo de mémoire privée et 0,047 s de temps CPU en 5 s. Dans cette exécution, WebView2 exécutait le port de test de diagnostic. |
| Affichages | Sur trois écrans physiques, à 100 %, une fenêtre de 720 x 600 est apparue au centre de l'espace de travail d'affichage de l'application active. Avec les coefficients WebView2 de 1, 1,25, 1,5 et 2, l'accessibilité de la ligne de fond et l'absence de débordement horizontal ont été vérifiées. |
| Lecteur connectable | Dans Windows isolé, un VHDX distinct est créé avec un volume NTFS et un fichier de contrôle. La carte a ouvert le répertoire Q: dans l'Explorateur. Après avoir déconnecté le volume, QuickSpace a affiché un message indisponible. Après reconnexion, la même carte a rouvert le répertoire, le contenu du fichier de contrôle a été conservé. Aucun support USB physique n’a été utilisé lors de l’exécution. |

Des vérifications de collecte et de recherche ont été effectuées sur une version de version avec un identifiant de profil distinct. Les correctifs ultérieurs concernaient l'initialisation et l'exécution automatique de WebView2. Pour répéter la mesure, préparez 500 raccourcis dans 10 catégories dans un profil de test, alternez la requête par un préfixe commun, une catégorie, un nom et un texte manquant avec effacement de ligne. Mesurez séparément l'apparence de HWND et la réponse de WebView2.

Les contrôles §30 pour les sept premières étapes sont indiqués ci-dessous. L'étape 2 couvre les raccourcis clavier et la fenêtre système, l'étape 3 - la sauvegarde et la restauration, les étapes 4 à 5 - les catégories, les cartes et le glisser-déposer. L'étape 6 inclut le chemin UNC inaccessible, l'étape 7 - paramètres, importation, exportation et connexion à Windows.

**Installation et suppression.** Dans Windows Sandbox avec Windows 11 Enterprise x64 (build 26100), la mise en réseau est désactivée, Node.js, Cargo, Rust et MSVC sont absents du PATH. Le NSIS final a installé l'application en `%LOCALAPPDATA%\QuickSpace`. Sans définir en externe le chemin d'environnement, WebView2 158.0.4370.61 a été chargé. Reçu une collection vide et une offre de démarrage automatique russe. Après avoir cliqué sur « Activer », la commande de démarrage a été enregistrée dans HKCU. Le redémarrage de Windows invité et la reconnexion ont lancé l'EXE installé avec `--autostart` avec la fenêtre masquée. Un redémarrage a montré une instance fonctionnelle. Après avoir quitté via la barre d'état système et supprimé silencieusement, l'EXE, le programme de désinstallation, l'entrée des programmes installés, la commande d'exécution automatique et le raccourci du menu Démarrer ont disparu. Le SHA-256 du fichier de configuration est resté le même, le fichier de contrôle sur le volume monté a été conservé.

**Corrections basées sur les résultats de l'exécution.** Dans l'image Sandbox d'origine, l'enregistrement WebView2 indiquait une version 157 manquante alors qu'il y avait des fichiers de version 158. Au départ, la fenêtre ne s'ouvrait pas. Une recherche de sauvegarde de l'environnement système a permis à l'application de s'exécuter dans l'image recréée. Lors de la première tentative d'activation de l'exécution automatique, l'absence de la valeur Run a été interprétée à tort comme un échec. Le traitement du code HRESULT a été corrigé et le script a été répété dans un profil propre. L'installation de Runtime à partir de zéro sur une machine où WebView2 est complètement absent n'est pas confirmée séparément. La tentative de suppression de l'enregistrement hérité dans la première image a entraîné l'erreur de mise à jour Microsoft Edge `0x80040902` ; c'était une image avec des fichiers Runtime préexistants.

**Artefact.** `QuickSpace_1.0.0_x64-setup.exe`, 300 951 473 octets. SHA-256 `1EEEF32CBDEB6D714316A6F8B605115F3AFE2694BBF563FC426FD5D24A5638C6`. Le résultat de la vérification Authenticode est `NotSigned`.

**Mise à l'échelle native, 8 décembre 2026.** Sur le moniteur physique DISPLAY1, quatre échelles système sont définies séquentiellement. Dans chaque mode, au-dessus d'une autre fenêtre active, le raccourci clavier appelle QuickSpace avec une collection isolée de 500 cartes. Les dimensions sont obtenues via `GetWindowRect` dans le contexte de Per-Monitor DPI Aware V2, DPI - via `GetDpiForWindow`.

| Échelle de Windows | DPI fenêtres | Taille de la fenêtre en pixels physiques | Taille de la zone WebView2 en pixels CSS |
|---|---:|---:|---:|
| 100% | 96 | 720 × 600 | 720 × 600 |
| 125% | 120 | 900 × 750 | 720 × 600 |
| 150% | 144 | 1080 × 900 | 720 × 600 |
| 200% | 192 | 1440 × 1200 | 720 × 600 |

Dans tous les modes, la fenêtre s'ouvrait au centre de la zone de travail de l'écran sélectionné. Toute la ligne du bas est visible et il n’y a pas de débordement horizontal. La saisie du « Projet 123 » a laissé une carte, l’effacement a renvoyé les 500. Les boutons de paramètres et de fermeture de la boîte de dialogue ont traité les clics. Après l'exécution, DISPLAY1 revient à 100 %. La relecture des paramètres a confirmé l'échelle d'origine des trois affichages. L'étape 8 est terminée. (RU: «Проект 123»)

### 7 décembre 2026 - étape 7

Sous Windows 11 x64, 17 tests Rust (`cargo test --manifest-path src-tauri/Cargo.toml --offline --locked`), une version Vite et une version Tauri ont été réalisés. Deux nouveaux tests vérifient la position au niveau du curseur et en haut de l'espace de travail avec un zoom de 150%, ainsi que le contenu de la sauvegarde avant de confirmer l'import.

| Vérifier | Résultat |
|---|---|
| Modification du thème, de l'opacité, de la largeur, de la hauteur et de la position dans WebView2 | Le thème d'apparence a changé avec succès. Avec une largeur de 640 et une hauteur maximale de 480 pixels logiques, la WebView atteint la largeur spécifiée et respecte la contrainte de hauteur. Le JSON chargé contenait les valeurs sélectionnées. |
| Enregistrement combiné et conflit | Réglez sur `Ctrl+Alt+F8`. Le test a pris `Ctrl+Alt+F9` à l'avance via Windows. Une tentative de remplacement a montré une erreur, mais les combinaisons enregistrées et enregistrées sont restées `Ctrl+Alt+F8`. |
| Erreurs d’exportation, d’annulation et d’importation | Les boîtes de dialogue système pour enregistrer et sélectionner un fichier, désélectionner et annuler le remplacement, échec avec une version inconnue du schéma de données et avec un conflit de clés pour la configuration importée ont été vérifiées. Le hachage du fichier de travail a été conservé en cas d'échec. |
| Réinitialisation et récupération | La réinitialisation a ramené la largeur à 720 et la clé standard, préservant l'UUID de la carte. L'importation inversée du JSON exporté a restauré le fichier d'origine octet par octet. La copie de sauvegarde correspondait à l'état immédiatement avant l'importation. Après un redémarrage, la catégorie sélectionnée a été restaurée. |
| Explorateur et plateau | Le répertoire de données de build de test s'ouvre. Les éléments du plateau ont ouvert le formulaire d'ajout et de configuration. La commande "Quitter" a terminé le processus normalement. |
| Premier lancement et connexion à Windows | Dans un bac à sable Windows distinct, la version standard EXE est vérifiée. Au début, l'exécution automatique a été désactivée. En cliquant sur Activer, vous avez créé une entrée de démarrage avec le chemin d'accès à l'EXE et l'argument `--autostart`. Après avoir redémarré le système d'exploitation invité et vous être reconnecté, le processus est apparu dans la session utilisateur avec une fenêtre masquée. Le redémarrage a montré cette fenêtre. La désactivation de l'exécution automatique via le menu natif de la barre d'état a supprimé l'entrée Windows. |

L'image invitée contenait des fichiers WebView2, mais l'application a initialement signalé que le Runtime était manquant. Pour vérifier, dans le profil invité vous avez explicitement indiqué le répertoire du moteur installé via `WEBVIEW2_BROWSER_EXECUTABLE_FOLDER`. Après vérification, le bac à sable unique est terminé. Les tests du bureau principal ont été effectués avec un ID d'application et une collection de tests distincts.

### 7 décembre 2026 - étape 6

Sous Windows 11 x64, nous avons effectué 15 tests Rust (`cargo test --manifest-path src-tauri/Cargo.toml --offline --locked`), une version Vite et une version EXE. Le nouveau test d'historique a testé la limite de dix enregistrements, ouvrant une fois un chemin enregistré, désactivant l'enregistrement et effaçant et sauvegardant les cartes favorites. La version EXE a chargé l'interface intégrée par elle-même et s'est terminée normalement via la barre d'état.

Les scripts fonctionnels sont exécutés dans WebView2 avec un profil distinct. La collection originale contenait 14 cartes, dont un répertoire avec du cyrillique et un espace, un chemin avec une lettre de lecteur manquante et une ressource UNC inexistante à `127.0.0.1`.

| Scénario | Résultat observé |
|---|---|
| Ajoutez une carte aux favoris via le menu, allez dans l'onglet système, redémarrez et décochez-la. | L'onglet montrait la même carte. L'UUID de catégorie et la taille de la collection sont conservés. Le décocher a renvoyé l’état favori vide. |
| Ouvrez un chemin inaccessible, puis sélectionnez un répertoire existant à l'aide de la touche Entrée. Vérifiez l'onglet avec l'historique précédemment complété. | L'erreur d'ouverture était affichée dans la fenêtre et l'heure d'ouverture du chemin manquant était laissée vide. Explorer opened the selected directory. Après une ouverture réussie, sa carte est devenue la première d'une liste de dix cartes. |
| Désactivez l'historique, effacez-le, ouvrez à nouveau la carte et redémarrez l'EXE. Then enable history recording. | Lorsqu'il est désactivé, l'onglet a disparu. Les dates d'ouverture sont restées vides après le nettoyage et la réouverture. Après l'avoir allumé, un onglet vide est apparu. |
| Basculez la vignette en mode compact et listez. Redémarrez l'application. | En mode compact, la taille de l'icône était de 18 pixels logiques. La ligne de liste montrait le chemin enregistré. Après un redémarrage, la liste a été restaurée. |
| Afficher les cartes avec une lettre de lecteur manquante et un répertoire réseau inaccessible. | Les deux étaient marqués « Indisponible ». Le retrait physique d'une clé USB dans ce test a été simulé par une lettre de lecteur manquante. |
| Envoyez des raccourcis et des touches de navigation via le protocole WebView2. | Vérification du focus de recherche, ouverture du formulaire et des paramètres, navigation dans les onglets et les cartes, Entrée, Tabulation et Échap. Sous la forme ouverte, la combinaison des changements d'onglets n'a pas changé le contexte. |

La première exécution a révélé la dépendance d'Entrée à l'égard de l'activation du bouton standard dans WebView2. Après avoir traité explicitement la clé, une deuxième exécution a vérifié à la fois l'erreur d'ouverture et le lancement réussi d'Explorer.

### 7 décembre 2026 - étape 5

L'équipe a effectué 14 tests Rust sur Windows 11 x64, dont deux nouveaux tests CRUD pour les opérations de raccourci et le tri. La commande `npm.cmd run tauri -- build --no-bundle` a construit l'interface Vite et un EXE autonome. Pour les tests fonctionnels, un deuxième EXE a été utilisé avec un identifiant d'application distinct et des répertoires avec des espaces et des caractères cyrilliques. La version normale a également chargé l'interface dans WebView2 et complétée via la barre d'état.

| Scénario | Résultat |
|---|---|
| Entrez un chemin existant, sélectionnez une icône et une couleur, modifiez le nom. Ajoutez à nouveau le même chemin. | Le nom a été remplacé par le chemin, l'aperçu a été mis à jour. La deuxième carte n'est apparue qu'après confirmation de l'avertissement. |
| Dans le formulaire, cliquez sur « Sélectionner un dossier... », sélectionnez un sous-dossier dans la boîte de dialogue système et enregistrez. Cliquez ensuite sur la fiche du répertoire parent. | Le chemin et le nom sélectionnés apparaissent dans le formulaire. Un clic sur la carte enregistrée a ouvert le bon répertoire dans l'Explorateur et masqué le lanceur. |
| Affichez à nouveau la fenêtre et faites-y glisser le dossier avec la souris depuis l'explorateur ouvert. | Un formulaire ouvert avec le chemin et le nom réels du dossier. Après sauvegarde et redémarrage, le raccourci était présent dans la collection. |
| Faites glisser la carte, puis répétez le geste pendant que la recherche est active. | Après le premier transfert, la commande enregistrée a changé. L'ordre a été maintenu pendant la perquisition. Le test Rust a testé séparément la permutation au sein de la catégorie tout en préservant les positions des cartes restantes. |
| À l'aide du menu contextuel, copiez le chemin, déplacez le raccourci vers une catégorie, modifiez le chemin en manquant, annulez puis confirmez la suppression. Essayez d'ajouter un fichier normal. | Le presse-papiers contenait le chemin exact. Le changement de catégorie est resté. Chemin inaccessible nécessitant une confirmation. Annuler a enregistré la carte, la confirmation a supprimé l'étiquette. Le fichier de contrôle reste sur le disque avec son contenu d'origine. Pour un fichier normal, le formulaire affichait une erreur. |

Lors de la reconstruction, le fichier de dépendances décompressé était absent du cache temporaire de Cargo. Les packages ont été restaurés à partir du `Cargo.lock` existant dans un cache séparé sous `src-tauri/target/`, après quoi `cargo test --manifest-path src-tauri/Cargo.toml --offline --locked` est passé. Dans le test de la boîte de dialogue système Windows, le même AutomationId a été trouvé pour un élément de liste et un bouton. La vérification sélectionne le bouton par type de contrôle et confirme le retour du chemin vers WebView2.

### 7 décembre 2026 - étape 4

Sous Windows 11 x64, 12 tests Rust ont été réussis (`cargo test --manifest-path src-tauri/Cargo.toml --offline --locked`), la build Vite et la build EXE jusqu'à `tauri build --no-bundle`. La version normale EXE a chargé l'interface et la configuration dans WebView2 et est sortie normalement via la barre d'état.

Des tests fonctionnels ont été effectués sur un assembly avec un ID d'application distinct. Pour la répétition, utilisez un coffre-fort séparé avec un plan v1, deux catégories et deux cartes, une dans chacune.

| Action | Résultat observé |
|---|---|
| Dans l'onglet « Travail », recherchez « Archive » par nom, fragment de chemin `Photos` et catégorie « Rest », en changeant la casse et en ajoutant des espaces. Entrez une chaîne sans correspondance, puis effacez la recherche. (RU: «Архив», «Работа», «Отдых») | Pour chacun des trois champs, une carte d'une catégorie différente a été trouvée. S'il n'y a aucune correspondance, « Aucun dossier trouvé » s'affiche. Après le nettoyage, la carte « Rapports » de « Travail » est à nouveau visible. (RU: «Отчёты», «Папки не найдены») |
| Créez une catégorie, changez son nom et sa couleur, faites glisser la catégorie existante par le marqueur, puis supprimez la catégorie « Travail » avec confirmation. Redémarrez l'application. (RU: «Работа») | La couleur et l'ordre enregistrés sont vérifiés. Pour « Rapports », la valeur `categoryId` est devenue `null`. Après un redémarrage, les deux cartes sont visibles dans « Tous » et la catégorie vide affiche son message. |
| Ouvrez une carte avec un chemin local manquant. | Un message apparaît dans la fenêtre indiquant que le répertoire n'est pas disponible. |
| Ouvrez une configuration avec 80 cartes et 20 catégories. | Lors de l'affichage du focus dans la recherche, la hauteur de la fenêtre est de 600 pixels logiques. La liste des cartes défile verticalement, les onglets défilent horizontalement. |

### 7 décembre 2026 - étape 3

`cargo test --manifest-path src-tauri/Cargo.toml --offline --locked` a terminé 11 tests. Tous ont réussi, y compris sept nouveaux tests de stockage. Les opérations de corruption de fichiers, d'écriture simultanée et de blocage ont été effectuées dans des répertoires temporaires distincts.

| Scénario | Résultat |
|---|---|
| Redémarrer | Une fois la catégorie créée, la nouvelle instance de stockage lit le même UUID et le même nom. La sauvegarde contenait la configuration précédente. |
| Modèles et versions | Une carte enregistrée avec un chemin UNC inaccessible a subi un cycle de lecture et de sérialisation. Les champs, liens et UUID non valides sont rejetés. Le répartiteur lit la v1 et rejette les versions inconnues, y compris les versions supérieures à la plage u32. |
| Récupération | Une fois le fichier principal endommagé, les octets d'origine ont été enregistrés séparément et les données de travail ont été restaurées à partir d'une copie. La récupération en l'absence du fichier principal a également été testée. S'il y a deux fichiers endommagés et une version non prise en charge, l'enregistrement est bloqué. |
| Conflit et échec d'écriture | Après 12 requêtes simultanées, toutes les catégories ont été conservées avec des numéros de série différents. Le blocage du remplacement de fichiers à l'aide des outils Windows a entraîné une erreur structurée. Le JSON original a été conservé, la relecture a eu lieu après la suppression du verrou. |
| Release EXE | Vite et Tauri ont préparé la candidature. Avec deux lancements consécutifs, WebView2 a reçu un schéma v1 sans aucun dossier ni catégorie via IPC. La copie de sauvegarde était présente, le SHA-256 du fichier principal correspondait au redémarrage. Les deux processus sont sortis du bac avec le code 0. |

### 6 et 7 décembre 2026 – étape 2

Des vérifications ont été effectuées sur Windows 11 x64 avec WebView2. La copie test de l'assemblage final a été terminée à partir du bac avec la commande « Quitter », code de sortie 0.

Le 7 décembre, nous avons repassé `cargo fmt --check`, quatre tests unitaires et la version release de Tauri. Pour l'EXE résultant, la fenêtre de démarrage, la réception de la version via IPC, le masquage avec le bouton, l'affichage avec la clé globale et la sortie de la barre d'état ont été vérifiés séparément. Le SHA-256 du fichier numérisé est `45E549F5281520947956DD04A1EC0BE2D1A958B52CEB0543369B3D4714038256`.

| Scénario | Observations |
|---|---|
| Clé globale | Windows a rejeté l'enregistrement de Ctrl+Alt+Space même lorsque QuickSpace a été arrêté. Ctrl+Alt+Shift+Space est sélectionné dans l'interface. Ce raccourci affichait et masquait la fenêtre. Une tentative répétée de sélectionner une combinaison occupée a sauvé celle qui fonctionnait. |
| Plateau et mise au point | Testé deux clics consécutifs sur la vraie icône dans la zone de notification, les commandes "Ouvrir QuickSpace" et "Quitter". Lorsque j'ai déplacé le focus sur le menu contextuel, le lanceur a disparu. Il n'y a pas de bouton QuickSpace distinct parmi les boutons de la barre des tâches. |
| Cycle de vie | Coché se cacher avec le bouton, Esc et la demande de fermeture du système. Le deuxième EXE s'est terminé avec le code 0 et a affiché la première fenêtre de processus. |
| Explorateur et dialogue | Le répertoire "Vérifier QuickSpace - Dossier" est sélectionné dans la boîte de dialogue système. La correspondance du chemin ouvert a été vérifiée via Windows Shell. Après ouverture, le lanceur a disparu. Vérification de l'annulation et de la clé globale lors de la sélection. Lors de la saisie d'un chemin manquant, Windows affichait un message, le lanceur restait visible. (RU: «Проверка QuickSpace — папка») |
| Géométrie | Sur trois affichages physiques à 100%, la fenêtre 720x360 apparaissait au centre des espaces de travail 1920x1032, 2560x1392 et 1080x2512, y compris les coordonnées négatives. Les échelles 125%, 150% et 200% sont vérifiées par test de calcul. La vérification de WebView2 à ces échelles de système reste dans la matrice de l'étape 8. |
| Autotests Rust | Les quatre tests couvrent le centrage, les limites de taille, les chemins non valides et la distinction entre répertoire, fichier et chemin manquant. La commande de nouvelle tentative est `cargo test --manifest-path src-tauri/Cargo.toml --locked --offline` lorsque le cache est plein. |

### 6 décembre 2026 - étape 1

Environnement source - Windows 11 Education x64, build 26300, WebView2 Runtime 158.0.4370.61, système Node.js 21.7.3 et npm 10.5.0. Vite 8.4.1 nécessite Node.js `^20.19.0 || >=22.12.0`. Node.js 24.22.3 est disponible pour le développement à partir du Codex d'exécution local. Lors de ma première vérification, Rust, MSVC et les bibliothèques du SDK Windows manquaient dans les chemins standard.

| Vérifier | Résultat |
|---|---|
| Intégrité des spécifications techniques | Les deux fichiers ont SHA-256 `2B0D7F014BA366ECFE475F8580B09BBC4CC27033C65B2759C6C07BAB3E082764`. |
| Dépendances frontales | `npm ci` sous Node.js 24.22.3 est exécuté à l'aide d'un fichier de verrouillage. La première exécution du système `npm.cmd` a sélectionné le nœud 21 dans son répertoire et a renvoyé `EBADENGINE`. Pour des tests purs, npm CLI est exécuté via un nœud 24 compatible. |
| Serveur de build et de développement | Vite 8.4.1 a réuni HTML, CSS, JS et SVG. Les requêtes vers `/`, `/main.js`, `/styles/base.css` et `/assets/logo.svg` ont renvoyé HTTP 200 sur `127.0.0.1:1420`. |
| Rendu du navigateur | Un profil Edge distinct a testé l'en-tête russe, l'apparence du SVG de Lucide et le mode navigateur sans IPC. |
| Environnement natif | Installation de Visual Studio Build Tools 2022 (17.14.37906.3), MSVC 14.44 et Windows SDK 10.0.26100.0. x64 `kernel32.lib` et `rc.exe` testés. Le `tauri info` final a confirmé les versions MSVC, WebView2, rustup 1.29.3, Rust/Cargo 1.100.1, x64 MSVC et Tauri réconciliées. |
| Release EXE | `tauri build --no-bundle` est sorti avec le code 0. Reçu AMD64 PE d'une taille de 8 901 120 octets. Lorsque Vite est désactivé, la fenêtre QuickSpace est ouverte. WebView2 chargé `http://tauri.localhost`, affichait le titre russe, le logo local, l'icône Lucide et la « Version 1.0.0 » via IPC. La fermeture de la fenêtre a terminé le processus avec le code 0. |
| Mode développement | `tauri dev` j'ai lancé Vite et débogué EXE par moi-même. Dans la fenêtre native, la source `http://127.0.0.1:1420`, les mêmes texte, icône et version sont vérifiés. Après un arrêt normal, la CLI s'est fermée avec le code 0. Le port Vite et les ports d'inspection temporaires WebView2 sont devenus libres. |
| Cible de test Rust | `cargo test --locked --offline --manifest-path src-tauri/Cargo.toml` a collecté une cible de test. Il y a 0 tests unitaires dans la phase d’initialisation. Des tests de modèles et de fonctionnement apparaîtront parallèlement à la mise en œuvre dans les étapes 3 et 5. |

API JS et CLI Tauri 2.13.0 et Lucide 1.88.0 installés. SortableJS sera nécessaire pour l'étape 5. Tauri 2.13.0 et tauri-build 2.8.0 sont corrigés dans Cargo.lock. Les deux caisses indiquent un minimum de Rust 1.92. Rust et Cargo 1.100.1 sont installés avec le profil minimal dans un répertoire temporaire. `cargo metadata --offline --locked --no-deps` a confirmé la version, la cible binaire et le manifeste de l'application.

Les critères de l'étape 1 ont été remplis. Le test de l'installation sur Windows propre et la matrice de scénarios système qui en résulte sont prévus pour l'étape 8.

### Répétez le test avec des outils temporaires

Sur cette machine, dans le terminal Codex, vous pouvez resélectionner le même environnement pour le processus PowerShell actuel. Lors du nettoyage du répertoire temporaire du système, utilisez une installation Rust normale de [README](../readme/README.fr.md).

```powershell
$node24 = (Get-Command node.exe -All | Where-Object Source -like '*CodexPrimaryRuntime*' | Select-Object -First 1).Source
$rustTools = Join-Path $env:TEMP 'quickspace-stage1-rust-01a24c98'
$env:CARGO_HOME = Join-Path $rustTools 'cargo'
$env:RUSTUP_HOME = Join-Path $rustTools 'rustup'
$env:Path = (Join-Path $env:CARGO_HOME 'bin') + ';' + (Split-Path $node24) + ';' + $env:Path
$npmCli = Join-Path (Split-Path (Get-Command npm.cmd).Source) 'node_modules/npm/bin/npm-cli.js'
& $node24 $npmCli ci
& $node24 $npmCli run tauri -- dev
```

## 1.2.0 · 2026-12-09

Vérifié sous Windows 11. L’anglais est présélectionné dans le programme d’installation. Les 15 langues et la conservation du choix après redémarrage ont été testées.
