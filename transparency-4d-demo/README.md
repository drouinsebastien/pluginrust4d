# transparency-4d — demo 4D

Projet 4D autonome de démonstration du plugin Rust `transparency-4d`.
Le projet cible Windows x64 et contient une copie compilée du plugin dans
`Plugins/transparency-4d.bundle`.

## Essai

1. Ouvrir `Project/TransparencyDemo.4DProject` dans 4D.
2. La fenêtre de démonstration s'ouvre au démarrage.
3. Cliquer sur un bouton pour appliquer l'opacité à la fenêtre complète.
4. Cliquer sur **Restaurer** pour revenir à l'opacité d'origine.

La fermeture de la fenêtre tente également de restaurer son style natif.
L'opacité affecte le contenu du formulaire et les contrôles, pas seulement
son fond. Les résultats peuvent varier selon la version de 4D et Windows.

## Reconstruire et recopier le plugin

Depuis la racine du dépôt, exécuter :

```powershell
.\transparency-4d-demo\Build-Plugin.ps1
```

Le script compile le plugin en Release, puis met à jour
`transparency-4d-demo/Plugins/transparency-4d.bundle`.
