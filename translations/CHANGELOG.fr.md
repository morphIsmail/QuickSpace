# Historique des changements

[English](CHANGELOG.en.md) · [普通话](CHANGELOG.cmn.md) · [हिन्दी](CHANGELOG.hi.md) · [Español](CHANGELOG.es.md) · [العربية الفصحى](CHANGELOG.ar.md) · [Français](CHANGELOG.fr.md) · [বাংলা](CHANGELOG.bn.md) · [Português](CHANGELOG.pt.md) · [Bahasa Indonesia](CHANGELOG.id.md) · [اردو](CHANGELOG.ur.md) · [Русский](CHANGELOG.ru.md) · [Deutsch](CHANGELOG.de.md) · [日本語](CHANGELOG.ja.md) · [Naijá](CHANGELOG.pcm.md) · [مصرى](CHANGELOG.arz.md)

[QuickSpace README](../docs/readme/README.fr.md)

## 1.2.0 · 2026-12-09

Choisissez l’une des 15 langues sur le premier écran du programme d’installation. L’anglais est sélectionné par défaut. Vous pouvez ensuite changer la langue dans les paramètres.

## Vider la collection

- Dans Paramètres → Données, choisissez « Vider la collection… » et confirmez. QuickSpace enregistre un export JSON complet dans le sous-dossier `exports` du dossier de configuration avant de supprimer les cartes et les catégories. Si l’export échoue, la collection reste intacte. Utilisez « Importer un fichier JSON… » pour la restaurer.

## 1.1.3

- Les onglets de catégorie sont déplacés vers les lignes suivantes le long de la largeur de la fenêtre. Lorsque la hauteur maximale est atteinte, la liste défile verticalement avec les cartes.
## 1.1.2

- Dans les formulaires pour dossiers et raccourcis, les 20 icônes sont visibles en même temps. L'icône et la couleur sélectionnées sont affichées dans l'aperçu. Les cartes et les catégories utilisent un seul jeu de 24 couleurs prédéfinies.
## 1.1.1

- Un clic droit sur les boutons d’arrière-plan et de lancement n’ouvre plus le menu du navigateur. Un menu d'actions avec un raccourci est disponible sur les cartes, et des commandes d'édition standard sont disponibles dans les champs de texte.

## 1.1.0

- En plus de l'ajout d'un dossier, il existe désormais un bouton « Ajouter un raccourci » pour les programmes et sites Web Windows locaux. Ces cartes prennent en charge les catégories, les favoris, l'historique et le transfert de collection via JSON.
## 1.0.2

- Dans la section « Données », vous pouvez activer séparément l'onglet « Favoris ». Dans le nouveau profil, les deux onglets système sont masqués et l'historique d'ouverture est désactivé. Lors de la mise à jour, le paramètre d'historique enregistré est utilisé.

## 1.0.1

- Le bouton « Ouvrir le dossier dans l'Explorateur » et la commande d'ouverture du répertoire unique associée ont été supprimés du panneau supérieur.
## 1.0.0 - 8 décembre 2026

### Étape 8 : Construire pour la distribution

- Testé des échelles Windows natives de 100 %, 125 %, 150 % et 200 % sur un moniteur physique. La fenêtre conserve sa position au centre de la zone de travail, la recherche et les paramètres sont disponibles aux quatre échelles.
- Un programme d'installation NSIS en russe pour Windows x64 avec un package WebView2 autonome a été compilé. Ajout d'instructions d'installation, de retrait et de montage.
- La recherche et le changement d’onglet sur les grandes collections ont été accélérés. Les chaînes de recherche sont préparées lors du chargement de la configuration et les cartes réutilisent leurs nœuds DOM.
- Démarrage fixe avec enregistrement obsolète de l'environnement système WebView2. L'exécution automatique gère correctement un profil Windows propre et s'enregistre pour l'utilisateur actuel. Lorsque vous désinstallez une application, Windows efface sa commande de démarrage.

### Étape 7. Paramètres et intégration avec Windows

- Cinq sections de paramètres ont été ajoutées. Le thème, la géométrie de la fenêtre, l'opacité de l'arrière-plan, le comportement d'ouverture et de focus, le dernier onglet et la combinaison globale sont conservés. En cas de conflit d'enregistrement, la combinaison précédente continue de fonctionner.
- Le premier lancement vous invite à activer l'exécution automatique. À partir de la barre d'état, vous pouvez ouvrir le formulaire d'ajout, accéder aux paramètres et basculer le lancement avec Windows.
- Exporter et importer des boîtes de dialogue système. Avant le remplacement, l'application vérifie les données et crée une copie de sauvegarde. La réinitialisation des paramètres enregistre les catégories, les cartes et l'historique.

### Étape 6. Favoris, historique et navigation

- Ajout des onglets "Favoris" et "Récents". L'historique stocke jusqu'à dix raccourcis ouverts avec succès. Vous pouvez désactiver l'enregistrement et effacer l'historique enregistré.
- La tuile, le mode compact et la liste des chemins sont disponibles dans les paramètres. Le mode d'affichage est restauré après le démarrage.
- Les cartes visibles reçoivent un indicateur d'indisponibilité après une vérification des antécédents. Les flèches déplacent le focus autour de la grille réelle, les raccourcis locaux ouvrent la recherche, les catégories, ajoutent un formulaire et des paramètres.

### Étape 5. Gestion des cartes

- Ajout d'un raccourci depuis la boîte de dialogue système, en utilisant le chemin saisi et en le faisant glisser depuis l'Explorateur. Le formulaire propose un nom de dossier, une sélection de catégorie, 20 icônes, une palette et une couleur personnalisée avec aperçu.
- Le menu contextuel permet d'ouvrir un répertoire, de copier un chemin, de modifier une fiche, de la déplacer vers une catégorie ou encore de supprimer un raccourci. Le référentiel fait la distinction entre un chemin en double, un répertoire inaccessible et un fichier normal.
- L'ordre des cartes est conservé après déplacement. Le tri au sein d'une catégorie préserve les positions des cartes restantes dans la collection globale.

### Étape 4. Interface principale

- Ajout d'une recherche par nom de dossier, chemin et catégorie, des onglets avec des étiquettes de couleur et une grille de cartes. Effacer la recherche restaure l’onglet sélectionné.
- Dans l'éditeur de catégories, vous pouvez modifier le nom, la couleur et l'ordre des onglets. Après avoir supprimé une catégorie, ses raccourcis restent dans la collection.
- La carte ouvre le répertoire enregistré dans l'Explorateur. Si le chemin n'est pas disponible, la fenêtre affiche un message. La hauteur de la fenêtre s'ajuste au contenu jusqu'à 600 pixels logiques, et la longue grille défile.

### Étape 3. Modèle de données

- Ajout de modèles de paramètres, de catégories et de cartes de schéma v1, vérifiant l'UUID, les connexions, l'ordre et les valeurs. Le chargement des cartes enregistrées ne nécessite pas d'accéder aux lecteurs et aux dossiers réseau spécifiés dans leurs chemins.
- Au lancement, l'interface lit la configuration via Rust. Ajout d'une commande de création de catégorie saisie pour l'étape suivante.
- L'entrée JSON utilise un fichier temporaire, un remplacement atomique et une sauvegarde. La récupération préserve l'original endommagé.

### Étape 2. Intégration du système

- Une fenêtre sans cadre s'ouvre dans la zone de travail du moniteur actif. Visibilité du plateau et de la touche globale. Le redémarrage activera l’instance existante.
- Si Windows rejette la combinaison par défaut, vous pouvez en choisir une autre pour la session en cours. Une nouvelle inscription précède la sortie de la précédente.
- La boîte de dialogue de sélection native ouvre le répertoire dans l'Explorateur. Pendant que l'utilisateur sélectionne un dossier, le lanceur reste visible. La commande "Quitter" dans la barre d'état termine le processus.

### Étape 1. Initialisation

- Ajout de la fenêtre de base Tauri 2, de la page de démarrage russe en HTML/CSS et Vanilla JavaScript, du logo local et de l'icône Lucide.
- Configuration de la version Vite, lecture de la version de Tauri et politiques de sécurité distinctes pour le développement et l'interface intégrée.
- Une architecture, une feuille de route en huit phases, des instructions de développement et un journal de révision ont été préparés.
- Le 6 décembre 2026, sous Windows 11 x64, lancement via Tauri dev, lancement indépendant de la release EXE avec Vite désactivé, réception de la version via IPC et fermeture régulière de la fenêtre ont été testés.
