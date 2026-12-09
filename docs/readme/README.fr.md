# QuickSpace

[English](README.en.md) · [普通话](README.cmn.md) · [हिन्दी](README.hi.md) · [Español](README.es.md) · [العربية الفصحى](README.ar.md) · [Français](README.fr.md) · [বাংলা](README.bn.md) · [Português](README.pt.md) · [Bahasa Indonesia](README.id.md) · [اردو](README.ur.md) · [Русский](README.ru.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [Naijá](README.pcm.md) · [مصرى](README.arz.md)

QuickSpace réunit dans une seule fenêtre les dossiers, les applications et les sites que vous ouvrez le plus souvent sous Windows 11 x64.

- Appuyez sur `Ctrl+Alt+Space` pour afficher le lanceur, puis recherchez un raccourci par nom, chemin ou catégorie.
- Regroupez vos raccourcis par tâche et associez-leur des couleurs et des icônes pour les repérer d’un coup d’œil.

![Fenêtre QuickSpace vide avec le bouton d’ajout du premier dossier](../screenshots/demo-1.jpg)

![QuickSpace avec des catégories et quatre cartes de raccourcis](../screenshots/demo-2.jpg)

Dernière mise à jour du README le 9 décembre 2026.

## Installation sous Windows 11 x64

1. Exécutez [QuickSpace_1.2.0_x64-setup.exe](../../src-tauri/target/release/bundle/nsis/QuickSpace_1.2.0_x64-setup.exe). L’assistant installe l’application pour l’utilisateur actuel. Il inclut le programme d’installation hors ligne de Microsoft Edge WebView2 Runtime. QuickSpace ne possède pas de signature numérique. Choisissez l’une des 15 langues sur le premier écran du programme d’installation. L’anglais est sélectionné par défaut. Vous pouvez ensuite changer la langue dans les paramètres.
2. Ouvrez QuickSpace depuis le menu Démarrer et choisissez si l’application doit démarrer avec Windows. Cliquez sur « Ajouter un dossier », sélectionnez le répertoire et enregistrez la carte. Pour rappeler la fenêtre, appuyez sur `Ctrl+Alt+Space`.
3. Pour désinstaller QuickSpace, choisissez « Quitter » dans la zone de notification, puis ouvrez Paramètres → Applications → Applications installées → QuickSpace → Désinstaller. La suppression des données personnelles est facultative. Exportez votre collection au format JSON pour la transférer.

## Données locales

Au premier lancement, QuickSpace crée une configuration vide dans `%LOCALAPPDATA%\app.quickspace.launcher\config.json`. À côté, `config.backup.json` contient le dernier état valide avant modification. Si le fichier principal est endommagé, l’application conserve ses octets d’origine dans `config.corrupt-<UUID>.json` et restaure la copie valide. Elle affiche une erreur si aucune sauvegarde valide n’existe ou si la version du schéma est incompatible.

## Utilisation du lanceur

Dans le formulaire de dossier ou de raccourci, choisissez une icône dans la grille et l’une des 24 couleurs. Les catégories utilisent la même palette. Pour conserver une ancienne couleur personnalisée lors d’un changement de nom, ne sélectionnez aucune couleur.

« Ajouter un raccourci », à côté de « Ajouter un dossier », accepte le chemin d’un programme ou l’adresse d’un site. Cliquez sur « Choisir un EXE… » ou saisissez un lien commençant par `https://` ou `http://`. Nommez la carte et enregistrez-la. Un clic lance le programme ou ouvre le site dans le navigateur par défaut.

- Au départ, les onglets « Favoris » et « Récents » sont masqués. Dans Paramètres → Données, cochez « Afficher l’onglet Favoris » pour retrouver les cartes marquées via le menu contextuel. « Enregistrer l’historique des ouvertures » active séparément « Récents », qui affiche les dix derniers raccourcis ouverts. Masquer un onglet conserve les favoris et l’historique. Un bouton distinct efface l’historique.
- Cliquez sur la roue dentée ou appuyez sur `Ctrl+,` pour choisir la présentation. La liste affiche le chemin complet. Le mode compact place le nom à côté de l’icône. Le choix persiste après redémarrage. Un dossier inaccessible porte la mention « Indisponible ».
- `Ctrl+F` active la recherche, `Ctrl+N` ouvre le formulaire d’ajout et `Ctrl+1` à `Ctrl+9` sélectionnent les onglets de gauche à droite. Depuis la recherche, ↓ sélectionne un résultat. Les flèches parcourent les cartes, Entrée ouvre la sélection et Tab passe au contrôle suivant.
- En haut, « Gérer les catégories » permet de définir ou de modifier un nom et une couleur. Faites glisser la poignée de gauche pour changer l’ordre. Les cartes d’une catégorie supprimée restent dans « Tout ».
- Cliquez sur « Ajouter un dossier ». Collez le chemin, cliquez sur « Choisir un dossier… » ou faites glisser un répertoire depuis l’Explorateur. Vérifiez le nom, la catégorie, l’icône et la couleur avant d’enregistrer. Les doublons et les chemins inaccessibles demandent une confirmation supplémentaire.
- Un clic ouvre le dossier. Le menu du clic droit permet de copier le chemin, de modifier la carte, de changer sa catégorie ou de supprimer le raccourci. Le contenu du dossier sur le disque est conservé.
- Faites glisser une carte pour enregistrer sa nouvelle position. Dans un onglet de catégorie, seules ses cartes sont réordonnées. Effacez la recherche avant de trier.
- Appuyez sur `Ctrl+Alt+Space` ou cliquez sur l’icône QuickSpace dans la zone de notification pour afficher ou masquer la fenêtre. Windows peut ranger l’icône parmi les icônes masquées.
- Si Windows ne parvient pas à enregistrer le raccourci clavier, cliquez sur « Modifier le raccourci » au bas de la fenêtre. Choisissez par exemple `Ctrl+Alt+F8` ou rétablissez `Ctrl+Alt+Space`. Une combinaison valide est conservée entre les sessions.
- Le bouton fléché, Échap et la fermeture de la fenêtre la masquent. Relancer l’EXE affiche l’instance existante. Pour arrêter l’application, choisissez « Quitter » dans le menu contextuel de l’icône.

## Paramètres et transfert des données

Au premier lancement, vous pouvez activer le démarrage avec Windows. Modifiez ensuite ce choix dans « Général » ou dans le menu de la zone de notification. En mode de démarrage masqué, seule l’icône apparaît après le premier lancement. Rouvrez la fenêtre avec le raccourci clavier, l’icône ou l’EXE.

« Apparence » règle le thème, la présentation des cartes, la largeur, la hauteur maximale, la position et l’opacité du fond. « Général » règle aussi le masquage de la fenêtre, la restauration de l’onglet et la confirmation de suppression des raccourcis.

« Données » permet d’exporter un fichier JSON, d’ouvrir le dossier de configuration, d’importer un fichier ou de réinitialiser les paramètres. Avant confirmation de l’importation, QuickSpace valide le fichier, crée une sauvegarde et affiche le nombre de catégories et de raccourcis ainsi que le futur état du démarrage automatique. La réinitialisation conserve la collection et l’historique.

Dans Paramètres → Données, choisissez « Vider la collection… » et confirmez. QuickSpace enregistre un export JSON complet dans le sous-dossier `exports` du dossier de configuration avant de supprimer les cartes et les catégories. Si l’export échoue, la collection reste intacte. Utilisez « Importer un fichier JSON… » pour la restaurer.

## Préparer l’environnement de développement

1. Installez Node.js 24 LTS avec npm ou une version conforme à `engines.node` dans `package.json`. Vérifiez `node --version` dans le terminal qui servira à la compilation.
2. Installez Microsoft C++ Build Tools avec « Développement Desktop en C++ », MSVC x64/x86 et le SDK Windows. Vérifiez la présence de Microsoft Edge WebView2 Runtime.
3. Installez Rust stable 1.94 ou ultérieur via rustup et sélectionnez `stable-x86_64-pc-windows-msvc`. Les commandes `rustc -Vv` et `cargo -V` doivent fonctionner dans PowerShell. [Prérequis de Tauri pour Windows](https://v2.tauri.app/start/prerequisites/).
4. À la racine du projet, installez les dépendances et vérifiez l’environnement.

```powershell
npm.cmd ci
npm.cmd run tauri -- info
```

Le premier téléchargement des outils et des paquets nécessite une connexion internet. L’interface et les icônes sont intégrées à l’application.

## Lancement en développement

```powershell
npm.cmd run tauri -- dev
```

Tauri lance Vite sur `127.0.0.1:1420` et ouvre une fenêtre native. Libérez le port s’il est occupé. Pour travailler uniquement sur le HTML et le CSS, lancez `npm.cmd run dev` et ouvrez l’adresse locale indiquée. La lecture de la version via IPC est disponible dans l’application.

## Compilation

```powershell
npm.cmd run build
npm.cmd run tauri -- build --no-bundle
```

La première commande vérifie la compilation de l’interface dans `dist/`. La seconde intègre les ressources et génère `src-tauri/target/release/quickspace.exe` avec MSVC x64. Windows 11 x64 et WebView2 suffisent pour exécuter ce fichier.

Exécutez `npm.cmd run tauri -- build --bundles nsis` pour créer le programme d’installation. La première fois, Tauri télécharge NSIS et le paquet hors ligne de WebView2. Le programme d’installation se trouve dans `src-tauri/target/release/bundle/nsis/`. [Distribution de Tauri sous Windows](https://v2.tauri.app/distribute/windows-installer/).

<a id="support"></a>

## Soutenir l’auteur

Si QuickSpace vous fait gagner du temps, vous pouvez soutenir son développement par un don. Merci pour votre soutien !

Pour envoyer des USDT, choisissez dans votre portefeuille le réseau indiqué sur la ligne de l’adresse.

| Devise | Réseau | Adresse de réception |
|---|---|---|
| USDT | TON | `UQAPT3mmPg193faFVScymcMPNTx5CLhYv63y1b8TnhgLQe54` |
| USDT | Tron (TRC-20) | `TRTkLwjxXET66bApx7ncnsBqMDtgvsR3Eh` |
| USDT | Ethereum (ERC-20) | `0xbC3C33CeA120F0Cb181fB4700C88a79e8aAA8BD9` |
| USDT | Solana | `AnySNuzgcweAEnkvpZTwrbJVh1h1xArejkpPotefeS9F` |
| BTC | Bitcoin | `bc1qq4lfzz2ndj642l4q5rmcxx6cs6f8vkpfv3upcy` |

## Documentation

QuickSpace est distribué sous licence MIT. Vous pouvez utiliser, modifier et distribuer le logiciel, y compris à des fins commerciales. Conservez l’avis de droit d’auteur et la licence dans les copies ou parties substantielles du logiciel. Les composants tiers relèvent des conditions de leurs titulaires respectifs. [Licence complète de QuickSpace](../../LICENSE.txt).

- [Cahier des charges](../../translations/SPEC.fr.md) et [copie dans la documentation](../translations/SPEC.fr.md).
- [Architecture et répartition des responsabilités](../translations/ARCHITECTURE.fr.md).
- [Étapes, tâches et critères de réception](../translations/ROADMAP.fr.md).
- [Scénarios de test, environnement et résultats obtenus](../translations/TESTING.fr.md).
- [Historique des modifications](../../translations/CHANGELOG.fr.md) et [consignes de développement](../../translations/AGENTS.fr.md).
