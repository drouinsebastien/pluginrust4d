# Plug-in 4D de test en Rust

Ce dépôt contient un plug-in natif 4D minimal écrit en Rust pour Windows x64.
Sa commande `RUST POC` retourne le `Longint` `42`.

## Contenu

- `src/lib.rs` : point d’entrée natif `FourDPackex` et traitement de la commande.
- `resources/manifest.json` : identité du plug-in et syntaxe publiée à 4D.
- `build-package.ps1` : compilation et création du bundle 4D.
- `4d-test/` : projet 4D de test, prêt à ouvrir et contenant le plug-in.

## Prérequis

- Rust avec la cible MSVC Windows x64 :
  `rustup target add x86_64-pc-windows-msvc`
- Les outils de compilation Visual C++ (MSVC).
- 4D Windows x64. Le projet utilise le format de projet 4D et ne demande aucune table.

## Compiler le plug-in

Depuis `poc-rust` :

```powershell
cargo test
.\build-package.ps1
```

Le script produit `nouveau-plugin-rust.bundle`. Pour actualiser le plug-in déjà
copié dans le projet de test après chaque compilation :

```powershell
Copy-Item .\nouveau-plugin-rust.bundle\Contents\Windows64\nouveau-plugin-rust.4DX `
  .\4d-test\Plugins\nouveau-plugin-rust.bundle\Contents\Windows64\ -Force
```

## Ouvrir et tester la base 4D

1. Ouvrir `4d-test\RustPluginTest.4DProject` avec 4D.
2. Dans l'Explorateur de méthodes, ouvrir `TEST_RUST_PLUGIN`.
3. Exécuter la méthode.
4. Le dialogue doit indiquer que `RUST POC` a retourné `42`.

Le projet de test utilise `4d-test\Plugins\nouveau-plugin-rust.bundle`. Le plug-in
doit être en 64 bits, et le bundle doit rester dans le dossier `Plugins` du
projet pour être chargé par cette base.

## Comment fonctionne ce plug-in

1. **Déclarer la commande.** `resources/manifest.json` déclare le plug-in (ID
   `15001`) et la syntaxe 4D `RUST POC:L`. Le suffixe `L` déclare un résultat
   `Longint`.
2. **Exporter le point d'entrée.** 4D appelle le symbole C `FourDPackex`. En Rust,
   il est exporté avec `#[no_mangle]` et `extern "system"` pour respecter l'ABI
   attendue par Windows.
3. **Initialiser l'API.** À l'initialisation, le plug-in annonce la version d'API
   supportée dans le bloc fourni par 4D. Les structures et pointeurs de fonction
   doivent respecter exactement l'ABI du SDK utilisé.
4. **Traiter la commande.** Le sélecteur `COMMAND_RUST_POC` identifie la commande.
   Le résultat est écrit dans le pointeur `result` au format attendu par 4D.
5. **Construire le bundle.** Cargo produit une DLL `cdylib`; le script la place
   dans `Contents\Windows64` et la nomme `.4DX`, avec le manifeste dans
   `Contents\Resources`.

Pour ajouter une commande, il faut lui attribuer un sélecteur stable, déclarer sa
syntaxe dans le manifeste, traiter son sélecteur dans `FourDPackex` et respecter
les types et conventions d'appel documentés par le SDK 4D. Les chaînes et
structures reçues de 4D ne doivent pas être interprétées comme des chaînes Rust
ou des structures natives sans conversion explicite.

## Vérifications et dépannage

- `cargo test` vérifie le résultat de la commande et la taille de la structure
  d'initialisation couverte par ce POC.
- Si 4D ne reconnaît pas la commande, vérifier le manifeste, le nom du bundle et
  le chemin `Plugins\...\Contents\Resources\manifest.json`.
- Si le plug-in ne se charge pas, vérifier l'architecture x64, le nom `.4DX`,
  l'ABI et la version de l'API ciblée.
- Ce POC expose une seule commande sans paramètres. Pour un plug-in de production,
  s'appuyer sur le SDK 4D correspondant à la version ciblée et tester chaque type
  d'argument, résultat, cycle d'initialisation et plateforme.
