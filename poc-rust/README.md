# Plugin de test Rust pour 4D

Plug-in 4D autonome Windows x64, reduit a une seule commande de test.

La commande `RUST POC:L` retourne l'entier `42`.

Tester et construire le bundle sous Windows avec la cible MSVC installee :

```powershell
cargo test
.\build-package.ps1
```

Le bundle genere se trouve dans `nouveau-plugin-rust.bundle`.