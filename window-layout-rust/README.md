# Window Layout Rust

Plugin expérimental Windows x64 pour placer une fenêtre 4D. Il est
indépendant du port `window-snapping-4d` et de son exemple.

La nouvelle base se trouve dans `window-layout-rust-demo`. Ouvrir
`Project\WindowLayoutDemo.4DProject` avec 4D 20.7 ou ultérieur sous Windows.
La fenêtre de démonstration propose quatre boutons, les raccourcis
Ctrl+Alt+flèche et l'activation du déplacement automatique à son chargement.

## Commandes

- `WL SNAP WINDOW(window; direction)` : place la fenêtre ; 1 = gauche,
  2 = droite, 3 = haut, 4 = bas.
- `WL ENABLE WINDOW(window)` : active la détection des déplacements.
- `WL DISABLE WINDOW(window)` : la désactive ; la destruction de la fenêtre
  la désactive également.
- `WL AUTO STATUS` : dernier résultat automatique à l'échelle du plugin,
  remis à zéro à chaque activation réussie ou déplacement traité.

Les commandes renvoient 0 en cas de succès. Les erreurs sont : -1 fenêtre
4D courante indisponible ou invalide ; -2 direction invalide ; -3 géométrie
ou coordonnées indisponibles ; -5 contraintes incompatibles avec la zone ;
-6 déplacement Windows refusé ; -7 appel effectué sur un autre thread que
celui de la fenêtre ; -8 activation/désactivation native impossible.

Passer `Current form window` depuis le contexte du formulaire et vérifier
le résultat de chaque commande. Les anciennes commandes `WL SNAP(direction)`,
`WL ENABLE` et `WL DISABLE` restent disponibles, mais dépendent d'une fenêtre
courante implicite qui n'est pas toujours disponible dans 4D.
La détection n'est activée que pour les fenêtres explicitement
enregistrées ; elle ne surveille pas les autres applications. Elle réagit à
la fin d'un déplacement, sans aperçu. Un redimensionnement n'est pas
considéré comme un déplacement. Les coins privilégient gauche/droite.

Pour une fenêtre enfant, la zone utilisable est le rectangle client de son
parent ; pour une fenêtre supérieure, c'est la zone de travail du moniteur.
Les tailles natives annoncées via `WM_GETMINMAXINFO` sont prises en compte,
mais leur correspondance avec toutes les contraintes de formulaire 4D n'est
pas garantie. Les bordures, le DPI, le snapping de Windows et les fenêtres
maximisées peuvent influencer le résultat. La détection dépend des messages
Windows de déplacement effectivement reçus par la fenêtre.

Après la première activation, Windows garde le module chargé jusqu'à la
fermeture du processus 4D : cela empêche un rappel natif vers du code
déchargé. Désactiver la détection à la fermeture du formulaire reste
recommandé.

## Développement

```powershell
cargo test
cargo build --target x86_64-pc-windows-msvc
```

Copier `target\x86_64-pc-windows-msvc\debug\window_layout_rust.dll` vers
`window-layout-rust-demo\Plugins\WindowLayoutRust.bundle\Contents\Windows64\WindowLayoutRust.4DX`
et `resources\manifest.json` vers le dossier `Contents\Resources` du bundle.
Ce binaire est une compilation de développement, pas une distribution signée.

La géométrie et les messages natifs ont été testés sur des fenêtres
Windows cachées. Le démarrage et le placement ont également été vérifiés dans
une copie isolée avec 4D 21.3. Les raccourcis et le glisser-déposer manuel
restent à vérifier dans l'interface.
