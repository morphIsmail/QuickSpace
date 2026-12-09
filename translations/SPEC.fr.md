# Spécifications techniques - QuickSpace v1.0

[English](SPEC.en.md) · [普通话](SPEC.cmn.md) · [हिन्दी](SPEC.hi.md) · [Español](SPEC.es.md) · [العربية الفصحى](SPEC.ar.md) · [Français](SPEC.fr.md) · [বাংলা](SPEC.bn.md) · [Português](SPEC.pt.md) · [Bahasa Indonesia](SPEC.id.md) · [اردو](SPEC.ur.md) · [Русский](SPEC.ru.md) · [Deutsch](SPEC.de.md) · [日本語](SPEC.ja.md) · [Naijá](SPEC.pcm.md) · [مصرى](SPEC.arz.md)

[QuickSpace README](../docs/readme/README.fr.md)

## 1. Informations générales

**Nom :** QuickSpace  
**Version :** 1.0.0  
**Type de produit :** Application de bureau  
**Système d'exploitation :** Windows 11, x64  
**Langue de l'interface :** Choisissez l’une des 15 langues sur le premier écran du programme d’installation. L’anglais est sélectionné par défaut. Vous pouvez ensuite changer la langue dans les paramètres.  
**Licence :** MIT. Le texte intégral se trouve dans le fichier racine [`LICENSE.txt`](../LICENSE.txt).

QuickSpace est une application de bureau légère permettant d'organiser et d'accéder rapidement aux dossiers de l'ordinateur local via un lanceur contextuel visuel.

L'application vous permet de créer des fiches de dossiers, de leur attribuer des noms arbitraires, de les répartir en catégories et de les ouvrir dans l'Explorateur Windows standard.

QuickSpace n'est pas un gestionnaire de fichiers et ne remplace pas l'Explorateur Windows.

### Principes de base

- Minimalisme.
- Grande vitesse.
- Facilité d'utilisation.
- Interface moderne.
- Faible consommation de ressources.
- Travail entièrement local.
- Aucune connexion Internet requise.
- Absence d'enregistrement et d'autorisation.
- Sécurité des données des utilisateurs.
- Possibilité d'extension supplémentaire des fonctionnalités.

---

## 2. Pile technologique

Utilisez les technologies suivantes :

| Technologie | Objectif |
|---|---|
| Tauri 2.x | La base d'une application de bureau |
| Rust | Backend et interaction avec Windows |
| HTML5 | Balisage de l'interface |
| CSS3 | Style d'interface |
| Vanilla JavaScript | Logique client |
| Vite | Environnement de développement et construction du frontend |
| JSON | Stockage de données local |
| Lucide Icons | Icônes d'interface |
| SortableJS | Glisser et déposer des éléments |
| WebView2 | Affichage de l'interface sous Windows |

Utilisez les versions actuelles stables et compatibles des dépendances.

Ne pas utiliser sauf si nécessaire :

- React.
- Vue.
- Angular.
- TypeScript.
- Electron.
- UI-frameworks.
- Cadres CSS.
- Bases de données.
- Serveurs externes.
- Services cloud.
- CDN.

Toutes les ressources requises doivent être fournies avec la demande.

Pour l'intégration du système, utilisez les plugins officiels Tauri 2 s'ils conviennent à la tâche.

---

## 3. Cas d'utilisation principal

1. L'utilisateur allume l'ordinateur.
2. QuickSpace démarre automatiquement avec Windows.
3. L'application s'exécute en arrière-plan et apparaît dans la barre d'état système.
4. L'utilisateur appuie sur la combinaison globale Ctrl + Alt + Espace.
5. La fenêtre QuickSpace apparaît au-dessus de l'application actuelle.
6. L'utilisateur sélectionne la catégorie souhaitée ou utilise la recherche.
7. L'utilisateur clique sur une fiche de dossier.
8. Le dossier s'ouvre dans l'Explorateur Windows standard.
9. QuickSpace est automatiquement masqué.
10. L'application continue de s'exécuter en arrière-plan.

L'appel d'une application ne doit pas dépendre du programme actuellement ouvert, à l'exception des restrictions du système Windows.

---

## 4. Fenêtre principale

La fenêtre principale est un lanceur pop-up compact.

### Exigences relatives aux fenêtres

- Sans cadre système standard.
- Sans l'en-tête Windows standard.
- Coins arrondis.
- La position par défaut est centrée sur le moniteur actif.
- Afficher au-dessus des fenêtres d'application normales.
- Absence d'un bouton séparé sur la barre des tâches.
- Possibilité de modifier les tailles via les paramètres.
- Prise en charge de plusieurs moniteurs.
- Fonctionnement correct lors de la mise à l'échelle de Windows.
- Limitation automatique de la taille de la zone de travail du moniteur.
- Se cacher au lieu de mettre fin au processus.

Tailles par défaut :

- Largeur : 720 pixels logiques.
- Hauteur maximale : 600 pixels logiques.
- La hauteur dépend de la quantité de contenu.
- Lorsqu'il y a un grand nombre de cartes, un défilement vertical apparaît.

### Structure de la fenêtre principale

1. Panneau supérieur.
2. Champ de recherche.
3. Panneau de catégorie.
4. Grille de cartes.
5. Panneau d'information inférieur.

---

## 5. Panneau supérieur

Placer dans le panneau supérieur :

- Logo QuickSpace.
- Nom de l'application.
- Bouton Ajouter un dossier.
- À côté se trouve le bouton « Ajouter un raccourci » pour un programme ou un site Web Windows local (à partir de la version 1.1).
- Bouton de gestion des catégories.
- Bouton Paramètres.
- Masquer le bouton de la fenêtre.

Pour les boutons, utilisez les icônes Lucide.

Lorsque vous survolez le bouton, affichez un court indice.

---

## 6. Rechercher

Placez le champ de recherche sous le panneau supérieur.

Espace réservé : "Rechercher le dossier..."

### Exigences

- Mise au point automatique lors de l'ouverture du lanceur.
- Recherchez en temps réel.
- Recherche insensible à la casse.
- Recherchez par nom de carte.
- Recherchez par chemin de dossier.
- Recherchez par nom de catégorie.
- Prise en charge de l'alphabet cyrillique et latin.
- Ignorez les espaces au début et à la fin de la demande.
- Bouton Effacer la requête de recherche.
- Afficher un message s'il n'y a aucun résultat.

La recherche doit fonctionner dans toutes les catégories, quel que soit l'onglet sélectionné.

Effacer une requête de recherche restaure la catégorie précédemment sélectionnée.

La recherche s'effectue uniquement parmi les cartes enregistrées, et non dans l'ensemble du système de fichiers de l'ordinateur.

---

## 7. Catégories

Les catégories sont conçues pour regrouper les cartes.

Onglet Système :

- Toutes.

Les catégories personnalisées sont créées indépendamment.

Exemples de catégories :

- Personnel.
- Travail.
- Développement.
- Documents.
- Projets.
- Contenu.

Ne créez pas de catégories et de dossiers de démonstration lors du premier lancement sans le consentement de l'utilisateur.

### Gestion des catégories

L'utilisateur doit être capable de :

- Créez des catégories.
- Renommez les catégories.
- Supprimer des catégories.
- Changer la couleur de la catégorie.
- Modifiez l'ordre des catégories par glisser-déposer.

Les catégories sont affichées dans des onglets horizontaux.

Les onglets de catégorie sont déplacés vers les lignes suivantes le long de la largeur de la fenêtre. Si la hauteur maximale est atteinte, les catégories et les cartes défilent ensemble verticalement.

Les catégories imbriquées ne sont pas fournies dans la version 1.0.

Lorsque vous supprimez une catégorie, ses fiches ne sont pas supprimées, mais sont transférées à l'état « Aucune catégorie ».

---

## 8. Cartes de dossiers

La carte est l'élément principal de l'interface.

### Contenu de la carte

- Icône.
- Nom du dossier.
- Couleur personnalisée.
- Indicateur de dossier indisponible si nécessaire.

Le chemin complet n'est pas affiché en permanence afin de ne pas surcharger l'interface.

Lorsque vous survolez une carte, affichez le chemin complet dans une info-bulle.

### Comportement

Un clic ouvre le dossier dans l'Explorateur Windows standard.

Aucun double-clic requis.

Si une demande d'ouverture d'un dossier réussit, QuickSpace est masqué si le paramètre correspondant est activé.

En cas d'erreur d'ouverture, la fenêtre reste visible et un message clair s'affiche.

### Menu contextuel de la carte

Lorsque vous faites un clic droit, un menu apparaît :

- Ouvrir le dossier.
- Copier le chemin.
- Modifier.
- Passer à la catégorie.
- Supprimer le raccourci.

La suppression d'une carte ne doit pas supprimer le dossier lui-même ou son contenu.

### Glisser et déposer

Utilisez SortableJS pour modifier l'ordre des cartes.

La commande est enregistrée automatiquement.

Le glisser-déposer ne doit pas entraîner l’ouverture accidentelle d’un dossier.

En mode de recherche active, la réorganisation est désactivée.

---

## 9. Ajout d'un dossier

Proposez trois façons d'ajouter :

1. Via le bouton « Ajouter un dossier ».
2. Grâce à l'insertion manuelle de chemin.
3. En faisant glisser un dossier de l'Explorateur Windows vers la fenêtre QuickSpace.

Pour sélectionner un dossier, utilisez la boîte de dialogue système Windows standard.

Pour le glisser-déposer externe, utilisez les fonctionnalités Tauri appropriées, et pas seulement le glisser-déposer HTML basé sur un navigateur.

### Formulaire d'ajout

Champs :

- Titre.
- Chemin d'accès au dossier.
- Catégorie.
- Couleur.
- Icône.

Boutons :

- Sélectionnez un dossier.
- Sauvegarder.
- Annuler.

### Comportement du formulaire

Après avoir sélectionné un dossier, remplacez automatiquement son nom réel.

L'utilisateur peut modifier le nom de la carte.

Le nom de la carte n'affecte pas le nom du dossier réel.

Fournissez un aperçu de la carte.

Vérifiez que le chemin est correct et que le dossier existe.

Lorsque vous essayez d'ajouter à nouveau le même chemin, affichez un avertissement, mais autorisez la création d'une carte distincte lorsque l'utilisateur confirme.

Si le dossier se trouve sur un lecteur ou une ressource réseau temporairement indisponible, autorisez l'enregistrement après un avertissement.

---

## 10. Modifier une carte

Le formulaire d'édition est similaire au formulaire d'ajout.

L'utilisateur peut modifier :

- Titre.
- Chemin.
- Catégorie.
- Couleur.
- Une icône.

Les modifications sont enregistrées localement.

Lors de la modification d'une carte, les fichiers et dossiers réels ne changent pas.

---

## 11. Icônes et couleurs

Utilisez les icônes Lucide.

Fournissez un ensemble d'icônes :

- Folder.
- Folder Open.
- File Text.
- Download.
- Image.
- Camera.
- Video.
- Music.
- Code.
- Briefcase.
- Archive.
- Book.
- Graduation Cap.
- Star.
- Heart.
- Hard Drive.
- Globe.
- Terminal.
- Settings.
- Package.

Lors de l'ajout et de la modification de dossiers et de raccourcis, affichez les 20 icônes dans une grille. Chaque icône possède une étiquette d'accessibilité et une info-bulle de survol.

La palette générale de cartes et de catégories comprend les couleurs de base suivantes :

- Jaune.
- Orange.
- Rouge.
- Rose.
- Violet.
- Bleu.
- Bleu clair.
- Vert.
- Brun.
- Gris.

Complétez l'ensemble avec du citron, de l'ambre, du corail, du bordeaux, de la framboise, du lilas, de l'indigo, du turquoise, de la menthe, de l'émeraude, de l'olive, du citron vert, du sable et du graphite. Dans les formulaires, choisissez une couleur parmi ces 24 échantillons. Lors de l'édition, une couleur personnalisée précédemment enregistrée est enregistrée jusqu'à ce qu'une nouvelle soit sélectionnée.

L'icône par défaut est Dossier.

La couleur par défaut est l'or neutre.

---

## 12. Modes d'affichage

Fournir trois modes.

### Tuile

- Grandes icônes.
- Le nom est sous l'icône.
- Grille adaptative.
- Mode par défaut.

### Compacte

- Petites icônes.
- Le nom est à droite de l'icône.
- Augmentation du nombre de cartes à l'écran.

### Liste

- Icône.
- Titre.
- Chemin d'accès au dossier.
- Une carte par ligne.

Le mode sélectionné est enregistré entre les lancements d'applications.

---

## 13. Raccourcis globaux

Combinaison par défaut :

Ctrl + Alt + Space.

La combinaison doit fonctionner globalement via le mécanisme d'enregistrement des raccourcis clavier du système.

Un nouveau clic masque la fenêtre.

Prévoir la modification de la combinaison globale dans les paramètres.

En cas de conflit avec un autre programme, affichez un message et suggérez de choisir une combinaison différente.

Ne désactivez pas définitivement la combinaison de travail précédente jusqu'à ce que la nouvelle soit enregistrée avec succès.

### Raccourcis locaux

| Combinaison | Action |
|---|---|
| Esc | Fermer un menu, une boîte de dialogue ou masquer une fenêtre |
| Enter | Ouvrir la carte sélectionnée |
| Flèches | Navigation entre les cartes |
| Ctrl + N | Ajouter un dossier |
| Ctrl + F | Concentrez-vous sur le champ de recherche |
| Ctrl + 1–9 | Changer de catégorie |
| Ctrl + , | Ouvrir les paramètres |
| Tab | Changer d'éléments d'interface |

Les raccourcis clavier ne doivent pas interférer avec la saisie de texte dans les formulaires.

---

## 14. Barre d'état système

L'application doit avoir sa propre icône dans la barre d'état système Windows.

Un clic sur l'icône affiche ou masque la fenêtre principale.

Menu contextuel :

- Ouvrez QuickSpace.
- Ajoutez un dossier.
- Paramètres.
- Exécutez avec Windows.
- Sortie.

Seule la commande Quitter arrête complètement l'application.

Fournit une protection contre l’exécution de plusieurs instances QuickSpace.

Lorsque vous redémarrez l'application, activez une instance existante.

---

## 15. Comportement de la fenêtre

QuickSpace doit prendre en charge :

- Masquer après avoir ouvert un dossier.
- Cachez-vous lorsque la mise au point est perdue.
- Masquer par Échap.
- Masquer en appuyant à nouveau sur la combinaison globale.
- Restauration lors d'un appel depuis le bac.
- Focus automatique sur la recherche.
- Effacement de la requête de recherche lors de la réouverture.

Lorsque la boîte de dialogue système permettant de sélectionner un dossier est ouverte, de modifier une carte ou de modifier des paramètres, le masquage automatique en cas de perte du focus doit être temporairement désactivé.

Position de la fenêtre :

- Centré sur le moniteur actif.
- En haut du moniteur actif.
- À côté du curseur de la souris.

La fenêtre ne doit pas s'étendre au-delà de la zone de travail disponible de l'écran.

---

## 16. Paramètres des applications

Les paramètres sont divisés en plusieurs groupes.

### Général

- Fonctionne avec Windows.
- Exécutez en mode furtif.
- Masquer après avoir ouvert un dossier.
- Cachez-vous lorsque la mise au point est perdue.
- Mémorisez la dernière catégorie sélectionnée.
- Confirmez la suppression des cartes.

### Apparence

- Thème léger.
- Thème sombre.
- Thème système.
- Mode d'affichage de la carte.
- Largeur de la fenêtre.
- Hauteur maximale de la fenêtre.
- Position de la fenêtre.
- Opacité de l’arrière-plan de la fenêtre.

Le paramètre d'opacité ne doit pas nuire à la lisibilité du texte. Si la transparence de la fenêtre système n'est pas disponible, utilisez un arrière-plan opaque sans erreur.

### Raccourcis clavier

- Changer la combinaison globale.
- Restauration de la combinaison standard.
- Aide sur les combinaisons locales.

### Données

- Exporter la configuration.
- Importer la configuration.
- Ouvrez le dossier de stockage des paramètres.
- Réinitialisez les paramètres de l'application.

### À propos du programme

- Nom de l'application.
- Version actuelle.
- Brève description.

N'ajoutez pas d'informations sur un auteur fictif, de licence ou de liens vers un site inexistant.

---

## 17. Favoris

Offre la possibilité de marquer une carte comme favorite.

Pour les cartes favorites, utilisez un onglet système distinct « Favoris ». Par défaut, l'onglet est masqué. Dans la section des paramètres « Données », vous pouvez l'activer en cochant la case « Afficher l'onglet Favoris ». Lorsque vous masquez l'onglet, les marques de la carte sont enregistrées.

La carte continue d'appartenir à sa catégorie principale.

L'ajout aux favoris ne crée pas de carte en double.

---

## 18. Dossiers récents

Fournissez un onglet système « Récent » distinct. Lors du premier lancement, l'enregistrement de l'historique est désactivé et l'onglet est masqué. La case « Enregistrer l'historique d'ouverture » permet d'enregistrer l'historique et d'afficher l'onglet indépendamment des « Favoris ».

Afficher les dossiers récents ouverts via QuickSpace.

La quantité maximale est de 10.

Tri - du plus récemment ouvert au plus ancien.

Ne suivez pas l'activité des utilisateurs dans l'Explorateur Windows ou d'autres programmes.

Prévoyez la désactivation de l’historique et son effacement.

---

## 19. Vérification de la disponibilité des dossiers

La candidature doit prendre en charge :

- Disques locaux.
- Disques externes.
- Clés USB.
- Dossiers réseau.
- Chemins UNC.
- Dossiers avec des espaces et du cyrillique dans le nom.

Si le dossier n'est pas disponible :

- La carte n'est pas supprimée.
- La carte s'affiche avec un indicateur d'indisponibilité.
- Lorsque vous essayez de l'ouvrir, un message s'affiche.
- L'utilisateur peut modifier le chemin.

Les contrôles d'accessibilité ne doivent pas bloquer l'interface.

N'analysez pas continuellement le système de fichiers.

Vérifiez les chemins de manière asynchrone si nécessaire, limitant ainsi la simultanéité des vérifications.

Une ressource réseau indisponible ne devrait pas provoquer le blocage du lanceur.

---

## 20. Stockage des données

Toutes les données sont stockées localement au format JSON.

Utilisez le répertoire de données d'application système obtenu via l'API Tauri Path.

Ne stockez pas les paramètres utilisateur dans le répertoire d'installation du programme.

Structure suggérée :

```text
QuickSpace/
├── config.json
└── config.backup.json
```

Le fichier config.json contient :

- Version du schéma de données.
- Paramètres des applications.
- Catégories.
- Cartes de dossier.
- Ordre des éléments.
- Favoris.
- Historique d'utilisation.

### Exemple de structure JSON

```json
{
  "schemaVersion": 1,
  "settings": {
    "theme": "system",
    "language": "en",
    "globalShortcut": "Ctrl+Alt+Space",
    "autostart": false,
    "startMinimized": true,
    "hideAfterOpen": true,
    "hideOnBlur": true,
    "rememberCategory": true,
    "confirmDelete": true,
    "showRecent": false,
    "showFavorites": false,
    "viewMode": "grid",
    "windowWidth": 720,
    "windowMaxHeight": 600,
    "windowPosition": "center",
    "backgroundOpacity": 100,
    "lastCategoryId": null
  },
  "categories": [
    {
      "id": "category-uuid",
      "name": "Разработка",
      "color": "#82A9F3",
      "order": 0
    }
  ],
  "folders": [
    {
      "id": "folder-uuid",
      "name": "Мои проекты",
      "path": "D:\\Projects",
      "categoryId": "category-uuid",
      "icon": "folder",
      "color": "#DCB264",
      "order": 0,
      "favorite": false,
      "createdAt": "2026-01-01T12:00:00Z",
      "updatedAt": "2026-01-01T12:00:00Z",
      "lastOpenedAt": null
    }
  ]
}
```

Utilisez l'UUID pour les identifiants.

Pour les cartes sans catégorie, utilisez categoryId avec la valeur null.

Les catégories système ne sont pas stockées comme les catégories d'utilisateurs classiques.

L'historique des dossiers récents est généré en fonction de lastOpenedAt.

Les données fournies sont un exemple de la structure, et non le contenu de la configuration lors du premier lancement.

### Conditions requises pour l'enregistrement

- Sauvegarde automatique après modifications.
- Écriture de fichiers sécurisée atomique ou équivalente.
- Protection contre l'enregistrement simultané.
- Une copie de sauvegarde de la dernière configuration correcte.
- Validation des données au chargement.
- Restauration à partir d'une sauvegarde si le fichier principal est endommagé.
- Prise en charge des futures migrations de schémas de données.

N'écrasez pas les données utilisateur endommagées sans créer une copie de sauvegarde.

---

## 21. Importation et exportation

L'utilisateur peut exporter la configuration vers un fichier JSON via la boîte de dialogue d'enregistrement du système.

L'importation s'effectue via la boîte de dialogue de sélection des fichiers système.

Avant l'importation :

1. Vérifiez le format du fichier.
2. Vérifiez la version schématique.
3. Vérifiez l'exactitude de la structure.
4. Créez une copie de sauvegarde de la configuration actuelle.
5. Demander la confirmation du remplacement des données.

Si l'importation échoue, la configuration actuelle doit rester inchangée.

La fusion de plusieurs configurations n'est pas requise dans la version 1.0.

---

Dans Paramètres → Données, choisissez « Vider la collection… » et confirmez. QuickSpace enregistre un export JSON complet dans le sous-dossier `exports` du dossier de configuration avant de supprimer les cartes et les catégories. Si l’export échoue, la collection reste intacte. Utilisez « Importer un fichier JSON… » pour la restaurer.

## 22. Conception des interfaces

Style visuel :

- Minimalisme moderne.
- Éléments de conception fluides.
- Facilité visuelle de Spotlight.
- Typographie soignée.
- Hiérarchie visuelle simple.
- Manque d'éléments décoratifs sans finalité fonctionnelle.

### Exigences de base

- Congés d’éléments : 8 à 12 px.
- Arrondi de la fenêtre principale : environ 16 px.
- Système d'indentation unifié.
- Des ombres douces.
- Palette de couleurs neutres.
- Signaler clairement le survol des commandes.
- États de mise au point visibles.
- Animations fluides d'une durée de 100 à 180 ms.
- Prise en charge des paramètres système pour réduire les animations.

### Police

Utiliser la pile système :

```css
font-family: "Segoe UI Variable", "Segoe UI", sans-serif;
```

### Thèmes de couleurs

Lumière :

- Contexte : #F7F8FA.
- Cartes : #FFFFFF.
- Texte principal : #202124.
- Texte secondaire : #6B7280.
- Bordures : #E5E7EB.
- Accentuation : #6366F1.

Sombre :

- Contexte : #18181B.
- Cartes : #242428.
- Texte principal : #F4F4F5.
- Texte secondaire : #A1A1AA.
- Bordures : #34343A.
- Accentuation : #818CF8.

Ajoutez toutes les couleurs primaires, tailles et remplissages aux propriétés personnalisées CSS.

N'utilisez pas d'images et d'émojis à la place des icônes de l'interface système.

---

## 23. Architecture du projet

Divisez l'application en modules logiques indépendants.

Frontend est responsable de :

- Affichage des interfaces.
- Formulaires.
- Recherche.
- Filtration.
- Navigation.
- Menus contextuels.
- Gestion de l'état de l'interface.

Le back-end est responsable de :

- Travailler avec le système de fichiers.
- Ouverture de dossiers.
- Vérification des chemins.
- Configuration en lecture et en écriture.
- Validation des données.
- Raccourcis globaux.
- Barre d'état système.
- Démarrage automatique.
- Gestion des fenêtres.

Le backend est la source de l’état enregistré de confiance.

Ne créez pas plusieurs mécanismes indépendants pour stocker les mêmes données.

### Structure du projet proposé

```text
quickspace/
├── src/
│   ├── index.html
│   ├── main.js
│   ├── assets/
│   │   ├── icons/
│   │   └── logo.svg
│   ├── styles/
│   │   ├── variables.css
│   │   ├── reset.css
│   │   ├── base.css
│   │   ├── layout.css
│   │   ├── components.css
│   │   └── themes.css
│   └── js/
│       ├── app.js
│       ├── state.js
│       ├── api.js
│       ├── folders.js
│       ├── categories.js
│       ├── search.js
│       ├── settings.js
│       ├── shortcuts.js
│       ├── context-menu.js
│       ├── drag-drop.js
│       ├── dialogs.js
│       ├── notifications.js
│       └── utils.js
├── src-tauri/
│   ├── capabilities/
│   ├── icons/
│   ├── src/
│   │   ├── main.rs
│   │   ├── lib.rs
│   │   ├── commands.rs
│   │   ├── config.rs
│   │   ├── models.rs
│   │   ├── folders.rs
│   │   ├── tray.rs
│   │   ├── shortcuts.rs
│   │   └── window.rs
│   ├── Cargo.toml
│   └── tauri.conf.json
├── tests/
├── docs/
├── package.json
├── vite.config.js
├── README.md
├── CHANGELOG.md
└── .gitignore
```

La structure est recommandée. Il pourra être adapté s'il existe une justification technique.

Ne créez pas de modules vides qui ne sont pas utilisés.

---

## 24. Backend API

Fournissez un ensemble limité de commandes Tauri tapées.

Exemples de commandes :

- get_config
- create_folder
- update_folder
- delete_folder
- reorder_folders
- create_category
- update_category
- delete_category
- reorder_categories
- open_folder
- check_folder_exists
- toggle_favorite
- clear_recent
- update_settings
- import_config
- export_config
- reset_settings
- register_global_shortcut
- show_launcher
- hide_launcher
- quit_app

Les noms des commandes peuvent être ajustés pendant le développement.

Toutes les commandes doivent renvoyer un résultat prévisible ou une erreur structurée.

Validez les données d’entrée du côté Rust.

Ne faites pas confiance aux données simplement parce qu'elles proviennent du frontend local.

---

## 25. Sécurité

QuickSpace ne doit pas :

- Supprimez les vrais dossiers.
- Renommez les vrais dossiers.
- Déplacez les fichiers.
- Modifiez le contenu des fichiers utilisateur.
- Envoyez les données utilisateur à Internet.
- Collectez la télémétrie.
- Exécutez des commandes arbitraires du système d’exploitation.
- Demander inutilement des droits d’administrateur.

Ouvrez les dossiers via une API système sécurisée ou un mécanisme Tauri limité approprié.

Ne formez pas de commandes shell en concaténant les entrées de l'utilisateur.

N'utilisez pas eval.

N'insérez pas de noms et de chemins personnalisés dans HTML sans une manipulation sécurisée.

Pour les fonctionnalités Tauri, utilisez les autorisations minimales requises.

Configurez la politique de sécurité du contenu.

Ne chargez pas de pages Web distantes dans la fenêtre principale de l'application.

---

## 26. Performances

L'application doit rester réactive lorsqu'il y a plusieurs centaines de cartes.

Indicateurs cibles :

- Apparition d'un lanceur déjà en cours d'exécution : jusqu'à 200 ms.
- Réponse à la recherche : jusqu'à 50 ms avec 500 cartes.
- Pas de charge de fond constante sur le processeur.
- Aucun blocage des opérations du système de fichiers dans UI.
- Aucun retard notable lors du changement de catégorie.
- Consommation minimale de RAM en tenant compte de WebView2.

Les métriques sont des cibles d’optimisation et non des valeurs garanties.

Les indicateurs réels doivent être mesurés au stade des tests.

---

## 27. Gestion des erreurs

Prévoir la gestion des situations suivantes :

- Le dossier n'existe pas.
- Le disque est déconnecté.
- La ressource réseau n'est pas disponible.
- Aucun droit d'accès.
- Échec de l'ouverture de l'Explorateur de fichiers.
- Échec de l'enregistrement de la configuration.
- Le fichier JSON est corrompu.
- Importation incorrecte.
- Conflit mondial de raccourcis clavier.
- Échec de l'activation de l'exécution automatique.
- Erreur d'initialisation de l'application.

Pour les erreurs non critiques, utilisez de petites notifications dans l'interface.

Pour les erreurs critiques, utilisez des messages de dialogue clairs.

Ne montrez pas d'exceptions non gérées ou de traces techniques à l'utilisateur au lieu d'un message clair.

---

## 28. Premier lancement

Au premier lancement, affichez une interface vide.

Message principal :

"Vos dossiers favoris sont toujours à portée de main."

Texte complémentaire :

"Ajoutez le premier dossier pour y accéder rapidement."

Bouton :

"Ajouter un dossier".

Afficher également une info-bulle avec un raccourci clavier global.

Suggérez d'activer l'exécution automatique avec Windows.

N'activez pas l'exécution automatique sans le consentement de l'utilisateur.

Ne créez pas de chemins de démonstration vers des dossiers inexistants.

---

## 29. Assemblage et distribution

Préparez :

- Mode développement.
- Assemblage de production.
- Programme d'installation pour Windows x64.
- Icône d'application.
- Icône de la barre d'état système.
- Instructions d'installation.
- Instructions d'auto-assemblage.

Utilisez les capacités d’assemblage Tauri standard.

Le format d'installation préféré est NSIS EXE.

Considérez la présence de Microsoft Edge WebView2 Runtime.

L'application après l'installation devrait fonctionner sans Node.js, Rust et sans environnement de développement.

Ne nécessite pas de connexion Internet pour une utilisation normale.

N'ajoutez pas de mises à jour automatiques dans la première version.

Ne considérez pas la demande comme signée par un certificat numérique s'il n'y a pas de signature réelle.

---

## 30. Tests

Vérifiez les scénarios suivants :

- Premier lancement.
- Relancez l'application.
- Création d'une carte.
- Modification d'une carte.
- Retirer une carte.
- Création et suppression d'une catégorie.
- Glissez et déposez des cartes.
- Faites glisser un dossier depuis l'Explorateur.
- Recherchez par nom et chemin.
- Ouverture d'un dossier local.
- Ouverture d'un dossier avec cyrillique en cours de route.
- Ouverture d'un dossier avec des espaces dans le chemin.
- Travailler avec un disque externe.
- Travailler avec un dossier réseau inaccessible.
- Fonctionnement global des raccourcis clavier.
- Conflit de raccourci clavier.
- Fonctionnement de la barre d’état système.
- Démarrage automatique.
- Masquer une fenêtre lorsque le focus est perdu.
- Fonctionnement de la boîte de dialogue de sélection du dossier système.
- Sauvegarde des paramètres après le redémarrage.
- Changer de thème visuel.
- Importer et exporter.
- Restauration d'une configuration endommagée.
- Travaillez sur plusieurs moniteurs.
- Mise à l'échelle de Windows à 100 %, 125 %, 150 % et 200 %.
- Travailler avec 500 cartes.
- Installation et désinstallation d'une application.

Ajoutez des tests automatiques pour les modèles de données, la validation, les migrations, la sauvegarde de la configuration et les opérations de base de la carte.

Les scénarios système qui nécessitent un véritable Windows doivent être vérifiés séparément.

---

## Raccourcis vers les programmes et sites dans la version 1.1

Le formulaire Ajouter un raccourci accepte le chemin complet vers l'EXE local ou une adresse HTTP/HTTPS. Le bouton « Sélectionner EXE » ouvre une boîte de dialogue système. Lorsque vous cliquez sur une carte enregistrée, QuickSpace lance l'EXE sans argument ou transmet l'adresse au navigateur par défaut. La sélection d'un fichier, l'enregistrement, la vérification de la disponibilité et l'importation ne déclenchent pas en eux-mêmes la cible. Les raccourcis prennent en charge l'édition, les catégories, la recherche, les favoris et l'historique, tout comme les dossiers.

Le champ `kind` de l'élément `folders` accepte `folder`, `program` ou `website`. L'absence de champ indique un dossier au format précédent. Pour un site Web, le champ `path` stocke l'adresse complète ainsi que les paramètres et un fragment.

## 31. Limites de la version 1.0

Ne pas implémenter dans la première version :

- Synchronisation cloud.
- Inscription des utilisateurs.
- Lancez des programmes arbitraires.
- Chantiers d'ouverture.
- Ouverture de fichiers individuels.
- Espaces de travail à partir de plusieurs ressources.
- Catégories imbriquées.
- Un gestionnaire de fichiers complet.
- Intégration dans le menu contextuel de l'Explorateur.
- Recherchez l'ensemble du système de fichiers.
- Plugins.
- Mise à jour automatique.
- Télémétrie.
- Intelligence artificielle.

L'architecture doit permettre d'ajouter ces fonctionnalités ultérieurement sans retravailler complètement l'application.

---

## 32. Étapes de développement

### Étape 1. Initialisation

- Créez le projet Tauri 2.
- Configurez Vite et Vanilla JavaScript.
- Préparer la structure du projet.
- Configurez la construction.
- Vérifiez le lancement de l'application.

### Étape 2. Intégration du système

- Créez une fenêtre pop-up.
- Implémentez une barre d’état système.
- Enregistrez un raccourci clavier global.
- Implémentez l’affichage et le masquage de la fenêtre.
- Implémentez l’ouverture des dossiers.
- Ajoutez une protection contre plusieurs instances.

### Étape 3. Modèle de données

- Créez des modèles Rust.
- Implémentez le stockage JSON.
- Ajoutez une validation.
- Implémentez la sauvegarde.
- Préparez un mécanisme de migration.

### Étape 4. Interface principale

- Panneau supérieur.
- Recherche.
- Catégories.
- Grille de cartes.
- États vides.
- Notifications.

### Étape 5. Gestion des cartes

- Ajout.
- Édition.
- Supprimer.
- Menu contextuel.
- Sélectionnez les icônes et les couleurs.
- Faites glisser et déposez.

### Étape 6. Fonctionnalités supplémentaires

- Favoris.
- Récent.
- Modes d'affichage.
- Vérification de la disponibilité des dossiers.
- Navigation au clavier.

### Étape 7. Paramètres

- Thèmes de l’interface.
- Démarrage automatique.
- Comportement de la fenêtre.
- Raccourcis clavier.
- Importer et exporter.

### Étape 8. Achèvement

- Test.
- Corrections de bugs.
- Optimisation.
- Documentation.
- Assemblage de l'installateur.

Chaque étape doit se terminer par un état de fonctionnement du projet.

---

## 33. Critères de préparation

QuickSpace 1.0 est considéré comme prêt si :

- L'application est installée sur Windows 11.
- L'application s'exécute sans environnement de développement.
- Le lanceur est appelé par le raccourci clavier global.
- La barre d'état système fonctionne correctement.
- Les cartes sont créées, modifiées et supprimées.
- Les catégories fonctionnent correctement.
- Les dossiers s'ouvrent dans l'Explorateur standard.
- La recherche fonctionne sans retards notables.
- Les paramètres sont enregistrés entre les exécutions.
- L'exécution automatique fonctionne une fois activée par l'utilisateur.
- L'importation et l'exportation fonctionnent correctement.
- Les dossiers inaccessibles ne provoquent pas de blocages.
- L'application fonctionne sans Internet.
- Les fichiers et dossiers réels de l'utilisateur ne sont pas modifiés.
- Il n’y a aucune erreur critique connue.
- Documentation et installateur préparés.

---

## 34. Instructions du Codex

Vous êtes un développeur d'applications de bureau expérimenté, spécialisé dans Tauri 2, Rust, JavaScript et Windows.

Il est nécessaire de développer l'application QuickSpace conformément à cette spécification technique.

Avant la mise en œuvre :

1. Étudiez les termes de référence dans leur intégralité.
2. Vérifiez le contenu du projet existant.
3. Vérifiez les outils installés et les dépendances.
4. Identifiez les éventuelles limitations techniques.
5. Préparer un plan de mise en œuvre cohérent.
6. Enregistrez les décisions architecturales dans la documentation.

Pendant le développement :

- Respectez les principes de KISS, DRY et YAGNI.
- Utilisez une architecture modulaire simple.
- Ne compliquez pas votre code inutilement.
- N'ajoutez pas de fonctionnalités qui ne figurent pas dans les spécifications techniques.
- Utilisez des noms clairs pour les variables et les fonctions.
- Partagez la responsabilité des modules.
- Vérifiez la compatibilité des dépendances.
- Utilisez la documentation officielle de Tauri 2.
- N'utilisez pas d'API Tauri 1 obsolètes.
- Ne remplacez pas les fonctionnalités fonctionnelles par des stubs.
- Ne cachez pas les erreurs de construction et de test.
- Ne modifiez pas les fichiers utilisateur existants sauf si nécessaire.
- N'exécutez pas de commandes destructrices.
- Après chaque étape, exécutez les vérifications disponibles.
- Mettre à jour la documentation au fur et à mesure de l'avancement du développement.

Créez les documents suivants :

- [README.md](../docs/readme/README.fr.md) - description, installation, lancement et assemblage.
- [CHANGELOG.md](CHANGELOG.fr.md) — historique des modifications.
- [docs/SPEC.md](../docs/translations/SPEC.fr.md)—spécification technique.
- [docs/ARCHITECTURE.md](../docs/translations/ARCHITECTURE.fr.md)—architecture des applications.
- [docs/ROADMAP.md](../docs/translations/ROADMAP.fr.md) — étapes de développement.
- [docs/TESTING.md](../docs/translations/TESTING.fr.md) — testez les scénarios et les résultats.
- [AGENTS.md](AGENTS.fr.md) — instructions permanentes pour les agents de codage.

Si l’exigence ne peut pas être mise en œuvre par les moyens choisis, décrivez-en la raison et proposez une alternative. Ne modifiez pas les exigences essentielles sans approbation.

Ne prétendez pas que les tests ou les builds ont réussi s'ils n'ont pas été réellement exécutés.

Commencez par analyser les termes de référence et préparer un plan. Procédez ensuite à la mise en œuvre de la première étape.
